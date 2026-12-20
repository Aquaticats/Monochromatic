/**
 Reads the command line of `wait-for-ended-silent-or-spinning-agents`: the state folder and the deadline are required, so no look
 is ever taken without knowing where the session's keys are or how long to keep looking.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import {
  type RequiredOption,
  requiredPositiveNumber,
  requiredSeconds,
  requiredText,
} from './required-option-values.ts';

/**
 The seconds between two looks when the caller names none, as the scratch script slept.
 */
export const AGENT_WATCH_PERIOD_SECONDS = 10;

/**
 The command's command line, for the error message.
 */
export const AGENT_WATCH_USAGE: string =
  'wait-for-ended-silent-or-spinning-agents --state-folder=<folder> --deadline-seconds=<n> [--runs-folder=<folder>] [--period-seconds=<n>] [--checkout-folder=<folder>]';

/**
 A command line this command cannot use.
 */
export class AgentWatchOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'AgentWatchOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command answers with

 @example
 ```ts
 throw agentWatchOptionsErrorOf('--state-folder is required.',);
 ```
 */
function agentWatchOptionsErrorOf(message: string,): Error {
  return new AgentWatchOptionsError(message,);
}

/**
 Describes one option for the checks that refuse it.

 @param value - the option's value as the parser read it

 @param name - the option's name, without the dashes

 @returns what a reader of an option needs to refuse it

 @example
 ```ts
 const option = optionOf({ value: 'a', name: 'state-folder', },);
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
    usage: AGENT_WATCH_USAGE,
    errorOf: agentWatchOptionsErrorOf,
  };
}

/**
 What one run of the agent watch was asked for.
 */
export type AgentWatchOptions = {
  /**
   The folder holding the session's keys and state files.
   */
  readonly stateFolder: string;

  /**
   How long the wait may take.
   */
  readonly deadlineSeconds: number;

  /**
   The folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   The seconds between two looks.
   */
  readonly periodSeconds: number;

  /**
   The checkout the agents' branches belong to, or nothing for the one this command runs in.
   */
  readonly checkoutFolder?: string;
};

/**
 Reads the command line.

 @param commandLine - arguments after the program name

 @returns what the run was asked for

 @throws AgentWatchOptionsError when an option is unknown, missing or unusable

 @example
 ```ts
 const options = parseAgentWatchOptions(['--state-folder=/state', '--deadline-seconds=60',],);
 ```
 */
export function parseAgentWatchOptions(commandLine: readonly string[],): AgentWatchOptions {
  try {
    /**
     What Node's own parser read.
     */
    const { values, } = parseCommandLine({
      commandLine,
      options: {
        'state-folder': { type: 'string', },
        'deadline-seconds': { type: 'string', },
        'runs-folder': { type: 'string', },
        'period-seconds': { type: 'string', },
        'checkout-folder': { type: 'string', },
      },
      usage: AGENT_WATCH_USAGE,
      errorOf: agentWatchOptionsErrorOf,
    },);
    return {
      stateFolder: requiredText(optionOf({
        value: values['state-folder'],
        name: 'state-folder',
      },),),
      deadlineSeconds: requiredSeconds(optionOf({
        value: values['deadline-seconds'],
        name: 'deadline-seconds',
      },),),
      runsFolder: (values['runs-folder'] === undefined)
        ? join(
          homedir(),
          ...DEFAULT_RUNS_FOLDER_IN_HOME,
        )
        : requiredText(optionOf({
          value: values['runs-folder'],
          name: 'runs-folder',
        },),),
      periodSeconds: (values['period-seconds'] === undefined)
        ? AGENT_WATCH_PERIOD_SECONDS
        : requiredPositiveNumber(optionOf({
          value: values['period-seconds'],
          name: 'period-seconds',
        },),),
      ...((values['checkout-folder'] === undefined) ? {} : { checkoutFolder: requiredText(optionOf({
        value: values['checkout-folder'],
        name: 'checkout-folder',
      },),), }),
    };
  }
  catch (error) {
    if (error instanceof AgentWatchOptionsError) {
      throw error;
    }
    throw new AgentWatchOptionsError(
      `${String(error,)}\nUsage: ${AGENT_WATCH_USAGE}`,
      { cause: error, },
    );
  }
}
