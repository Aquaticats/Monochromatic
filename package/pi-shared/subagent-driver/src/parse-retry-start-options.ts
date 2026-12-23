/**
 Reads the command line of the retrying start: how long it keeps asking, how long it waits between asks, and the pool gate's own
 words after a `--`.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import {
  type OptionSpecs,
  parseCommandLine,
  textOfOption,
} from './parse-command-line-options.ts';
import {
  POOL_GATE_OPTION_SPECS,
} from './parse-pool-gate-options.ts';
import {
  DEFAULT_RUNS_FOLDER_IN_HOME,
  TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
} from './run-settings-of-one-run.ts';

/**
 The command's command line, for the error message.
 */
export const RETRY_START_USAGE =
  'retry-pi-run-start-until-a-pool-has-room --deadline-seconds=<n> --period-seconds=<n> [--] <pool gate options>';

/**
 The word that separates this command's own options from the pool gate's, which a caller may write and which a task runner may drop.
 */
const SEPARATOR = '--';

/**
 The options the retrying start alone reads, which it takes wherever they stand and never hands to the pool gate.
 */
export const RETRY_START_OWN_OPTION_SPECS: OptionSpecs = {
  'deadline-seconds': { type: 'string', },
  'period-seconds': { type: 'string', },
};

/**
 The options the retrying start accepts: its own durations, then every option the pool gate takes.
 */
export const RETRY_START_OPTION_SPECS: OptionSpecs = {
  ...RETRY_START_OWN_OPTION_SPECS,
  ...POOL_GATE_OPTION_SPECS,
  // The pool gate takes an empty --session-of and refuses it in its own sentence. The retrying start only forwards the gate's
  // words and never reads that value, so its parser refuses an empty one before forwarding. Keep the difference beside the option.
  'session-of': { type: 'string', },
};

/**
 This command's own options, which it reads wherever they stand and never hands to the pool gate.
 */
const OWN_OPTION_NAMES = Object.keys(RETRY_START_OWN_OPTION_SPECS,);
/**
 The words that begin this command's own options.
 */
const OWN_OPTION_FLAGS = OWN_OPTION_NAMES.map(function optionFlag(name,) {
  return `--${name}=`;
},);
/**
 The option prefixes this command reads itself.
 */
const OWN_OPTIONS = new Set(OWN_OPTION_FLAGS,);

/**
 A command line the retrying start cannot use.
 */
export class RetryStartOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'RetryStartOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw retryStartOptionsErrorOf('--deadline-seconds is required.',);
 ```
 */
function retryStartOptionsErrorOf(message: string,): Error {
  return new RetryStartOptionsError(message,);
}

/**
 What the retrying start was asked for.
 */
export type RetryStartOptions = {
  /**
   How long it keeps asking for a slot.
   */
  readonly deadlineSeconds: number;

  /**
   How long it waits between asks.
   */
  readonly periodSeconds: number;

  /**
   The pool gate's words, which are also repeated by the line that says no slot freed.
   */
  readonly words: readonly string[];
};

/**
 Reads the command line.

 This command reads its own two options wherever they stand, and hands every other word to the pool gate, so a `--` between them
 is optional: a task runner may drop a second `--` before it reaches the script. The gate has no `--deadline-seconds` and no
 `--period-seconds` of its own, so a word of either name can only be this command's. Start this command for a waiting run with
 `node src/retry-pi-run-start-until-a-pool-has-room.ts` under the environment launcher, so no task runner stays as its parent
 while it waits.

 @param commandLine - arguments after the program name

 @returns what the retrying start was asked for

 @throws RetryStartOptionsError when an option is missing or unusable, or no word for the pool gate was given

 @example
 ```ts
 const options = parseRetryStartOptions(['--deadline-seconds=7200', '--period-seconds=30', '--name=a',],);
 ```
 */
export function parseRetryStartOptions(commandLine: readonly string[],): RetryStartOptions {
  /**
   What Node's own parser read.
   */
  const { values, } = parseCommandLine({
    commandLine: commandLine.filter(function isNoSeparator(word,) {
      return word !== SEPARATOR;
    },),
    options: RETRY_START_OPTION_SPECS,
    usage: RETRY_START_USAGE,
    errorOf: retryStartOptionsErrorOf,
  },);
  /**
   This command's own words.
   */
  const own: string[] = [];
  for (const word of commandLine) {
    /**
     The option word before its value.
     */
    const flag = word.slice(
      0,
      word.indexOf('=',) + 1,
    );
    if (OWN_OPTIONS.has(flag,)) {
      own.push(word,);
    }
  }
  /**
   The pool gate's words: every word that is neither this command's nor a separator.
   */
  const words = commandLine.filter(function isTheGates(word,) {
    return (word !== SEPARATOR) && (!own.includes(word,));
  },);
  if (words.length === 0) {
    throw retryStartOptionsErrorOf(`no pool gate word was given.\nUsage: ${RETRY_START_USAGE}`,);
  }
  /**
   The folder the runs live in, as the command line wrote it.
   */
  const runsFolderGiven = textOfOption({
    values,
    name: 'runs-folder',
  },);
  /**
   The folder the runs live in, which a resumed run folder is read under.
   */
  const runsFolder = (runsFolderGiven === '')
    ? join(
      homedir(),
      ...DEFAULT_RUNS_FOLDER_IN_HOME,
    )
    : runsFolderGiven;
  /**
   Every value the command reads and checks, handed to the one check: the task time limit is the gate's and launcher's to refuse,
   and the run's name is required by the gate rather than by this forwarding command.
   */
  const checked = checkRunSettings({
    values: {
      deadlineSeconds: values['deadline-seconds'],
      periodSeconds: values['period-seconds'],
      runsFolder,
      ...(values.name === undefined ? {} : { name: values.name, }),
      ...(values.branch === undefined ? {} : { branch: values.branch, }),
      ...(values.base === undefined ? {} : { base: values.base, }),
      ...(values.prompt === undefined ? {} : { promptFile: values.prompt, }),
      ...(values['cpu-percent'] === undefined ? {} : { cpuPercent: values['cpu-percent'], }),
      ...(values.memory === undefined ? {} : { memory: values.memory, }),
      ...(values.tasks === undefined ? {} : { taskCount: values.tasks, }),
      ...(values.wall === undefined ? {} : { wallSeconds: values.wall, }),
      noEnforceTaskTimeLimit: values[TASK_TIME_LIMIT_NOT_ENFORCED_OPTION],
      ...(values.run === undefined ? {} : { runNumber: values.run, }),
      ...(values.session === undefined ? {} : { session: values.session, }),
      ...(values['session-of'] === undefined ? {} : { sessionOf: values['session-of'], }),
      ...(values.provider === undefined ? {} : { provider: values.provider, }),
      ...(values.model === undefined ? {} : { model: values.model, }),
      ...(values['turn-cap'] === undefined ? {} : { turnCap: values['turn-cap'], }),
      ...(values['idle-seconds'] === undefined ? {} : { idleSeconds: values['idle-seconds'], }),
      ...(values['checkout-folder'] === undefined ? {} : { checkoutFolder: values['checkout-folder'], }),
    },
    required: [
      'deadlineSeconds',
      'periodSeconds',
      'runsFolder',
    ],
    taskLimit: { enforce: false, },
    errorOf: retryStartOptionsErrorOf,
    usage: RETRY_START_USAGE,
  },);
  return {
    deadlineSeconds: checked.deadlineSeconds,
    periodSeconds: checked.periodSeconds,
    words,
  };
}
