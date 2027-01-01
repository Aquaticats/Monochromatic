/**
 Reads the command line of the pool gate. The options it reads are the ones it has to act on; every other word is the launcher's
 and is passed on untouched, in the order it was written, so the two commands keep one vocabulary rather than two.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import {
  type OptionSpec,
  type OptionSpecs,
  parseCommandLine,
  textOfOption,
} from './parse-command-line-options.ts';
import {
  DEFAULT_RUNS_FOLDER_IN_HOME,
  SHARED_START_OPTION_SPECS,
  TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
  optionSpecsWithOptionsInsertedAfter,
} from './run-settings-of-one-run.ts';

/**
 The gate's command line, as the pool gate reads it: the launcher's own options, plus the ones only this command reads.
 */
export const POOL_GATE_USAGE: string =
  'start-pi-run-when-a-pool-has-room --name=<run name> [--provider=<name>] [--model=<name>] [--wall=<seconds>] '
    + '[--session-of=<run folder>] [--runs-folder=<folder>] [--counts-only] [<worktree launcher options>]';

/**
 The old `--cpu` option the pool gate passes on to the launcher, which refuses it in its own sentence.
 */
const LEGACY_CPU_OPTION: OptionSpec = { type: 'string', };

/**
 The options the pool gate reads beside the shared start options and the old `--cpu` it forwards.
 */
const GATE_OWN_OPTION_SPECS: OptionSpecs = {
  // The gate reads an empty --session-of itself and refuses it in its own sentence, so an empty value passes the parser.
  'session-of': {
    type: 'string',
    allowEmpty: true,
  },
  'counts-only': { type: 'boolean', },
};

/**
 The options the pool gate alone takes: the old `--cpu` it forwards and the two it reads itself.
 */
export const POOL_GATE_ONLY_OPTION_SPECS: OptionSpecs = {
  cpu: LEGACY_CPU_OPTION,
  ...GATE_OWN_OPTION_SPECS,
};

/**
 The options the pool gate accepts: the shared start options, the old `--cpu` beside `--prompt`, then its own options.
 */
export const POOL_GATE_OPTION_SPECS: OptionSpecs = {
  ...optionSpecsWithOptionsInsertedAfter({
    options: SHARED_START_OPTION_SPECS,
    after: 'prompt',
    inserted: { cpu: LEGACY_CPU_OPTION, },
  },),
  ...GATE_OWN_OPTION_SPECS,
};

/**
 The option that names the run.
 */
export const NAME_OPTION = '--name=';

/**
 The option that asks for the counts and no start.
 */
export const COUNTS_ONLY_OPTION = '--counts-only';

/**
 The option that names the folder the runs live in.
 */
export const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the provider a run asks for.
 */
export const PROVIDER_OPTION = '--provider=';

/**
 The option that names the model a run asks for.
 */
export const MODEL_OPTION = '--model=';

/**
 The option that names how long a run may last, in seconds.
 */
export const WALL_OPTION = '--wall=';

/**
 The option that names a finished run whose session this run resumes.
 */
export const SESSION_OF_OPTION = '--session-of=';

/**
 The value an option has when the line does not carry it.
 */
const ABSENT = '';

/**
 A command line the pool gate cannot use.
 */
export class PoolGateOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'PoolGateOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw poolGateOptionsErrorOf('--name is required.',);
 ```
 */
function poolGateOptionsErrorOf(message: string,): Error {
  return new PoolGateOptionsError(message,);
}

/**
 What the pool gate was asked for.
 */
export type PoolGateOptions = {
  /**
   The run's name, which is also the start of its run folder's name. Absent when the caller asked only for the counts, which
   name no run.
   */
  readonly name?: string;

  /**
   Folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   Whether to print the counts and start nothing.
   */
  readonly countsOnly: boolean;

  /**
   The provider the run asks for, which the gate may replace with another pool's.
   */
  readonly provider?: string;

  /**
   The model the run asks for, which the gate may replace with another pool's.
   */
  readonly model?: string;

  /**
   How long the run may last in seconds, which is doubled for a pool that answers more slowly.
   */
  readonly wallSeconds?: number;

  /**
   The finished run whose session this run resumes, which stays on the pool it named.
   */
  readonly sessionOfRunFolder?: string;

  /**
   Every word of the command line, in order, which the gate hands the launcher with its own changes applied.
   */
  readonly commandLine: readonly string[];
};

/**
 Reads the folder the runs live in, which is the coordinator's own under the home directory unless the caller names one.

 @param given - the folder the caller named, empty when it named none

 @returns the folder

 @example
 ```ts
 const folder = runsFolderOf('',);
 ```
 */
function runsFolderOf(given: string,): string {
  return (given === ABSENT)
    ? join(
      homedir(),
      ...DEFAULT_RUNS_FOLDER_IN_HOME,
    )
    : given;
}

/**
 Reads the command line.

 @param commandLine - arguments after the program name

 @returns what the gate was asked for

 @throws PoolGateOptionsError when the run's name is missing or empty, or a limit cannot be read

 @example
 ```ts
 const options = parsePoolGateOptions(['--name=copy-route',],);
 ```
 */
export function parsePoolGateOptions(commandLine: readonly string[],): PoolGateOptions {
  /**
   What Node's own parser read.
   */
  const { values, } = parseCommandLine({
    commandLine,
    options: POOL_GATE_OPTION_SPECS,
    usage: POOL_GATE_USAGE,
    errorOf: poolGateOptionsErrorOf,
  },);
  /**
   Whether the caller asked only for the counts and no start.
   */
  const countsOnly = commandLine.includes(COUNTS_ONLY_OPTION,);
  /**
   The folder the runs live in.
   */
  const runsFolder = runsFolderOf(textOfOption({
    values,
    name: 'runs-folder',
  },),);
  /**
   The finished run this run resumes, as the command line wrote it, or nothing when the line does not carry the option.
   */
  const sessionOfValue = commandLine.find(function namesTheRunToResume(argument,) {
    return argument.startsWith(SESSION_OF_OPTION,);
  },);
  /**
   Every value the gate reads and checks, handed to the one check: the run's name is required unless only the counts are asked
   for, and the task time limit is the launcher's to refuse.
   */
  const checked = checkRunSettings({
    values: {
      name: values.name,
      runsFolder,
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
      ...(values.provider === undefined ? {} : { provider: values.provider, }),
      ...(values.model === undefined ? {} : { model: values.model, }),
      ...(values['turn-cap'] === undefined ? {} : { turnCap: values['turn-cap'], }),
      ...(values['idle-seconds'] === undefined ? {} : { idleSeconds: values['idle-seconds'], }),
      ...(values['checkout-folder'] === undefined ? {} : { checkoutFolder: values['checkout-folder'], }),
      ...(sessionOfValue === undefined ? {} : { sessionOf: sessionOfValue.slice(SESSION_OF_OPTION.length,), }),
    },
    required: countsOnly
      ? ['runsFolder',]
      : [
        'name',
        'runsFolder',
      ],
    taskLimit: { enforce: false, },
    errorOf: poolGateOptionsErrorOf,
    usage: POOL_GATE_USAGE,
  },);
  return {
    ...(checked.name === undefined ? {} : { name: checked.name, }),
    runsFolder: checked.runsFolder,
    countsOnly,
    ...(checked.provider === undefined ? {} : { provider: checked.provider, }),
    ...(checked.model === undefined ? {} : { model: checked.model, }),
    ...(checked.wallSeconds === undefined ? {} : { wallSeconds: checked.wallSeconds, }),
    ...(checked.sessionOf === undefined ? {} : { sessionOfRunFolder: checked.sessionOf, }),
    commandLine,
  };
}
