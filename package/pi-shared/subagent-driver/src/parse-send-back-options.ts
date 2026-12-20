/**
 Reads the command line of `send-back-an-ended-agent`: the run name, the new attempt's number, the brief and the folders.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  DEFAULT_RUNS_FOLDER_IN_HOME,
  DEFAULT_STATE_FOLDER_IN_HOME,
} from './reviewer-of-a-change.ts';
import {
  type RequiredOption,
  requiredPositiveNumber,
  requiredText,
} from './required-option-values.ts';

/**
 The command's command line, for the error message.
 */
export const SEND_BACK_USAGE: string =
  'send-back-an-ended-agent --name=<full run name> --run=<new run number> (--brief=<file> | --turn-cap-continue) [--branch=<branch>] [--runs-folder=<folder>] [--checkout-folder=<folder>] [--state-folder=<folder>] [--turn-cap=<n>]';

/**
 A command line this command cannot use.
 */
export class SendBackOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'SendBackOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command answers with

 @example
 ```ts
 throw sendBackOptionsErrorOf('--name is required.',);
 ```
 */
function sendBackOptionsErrorOf(message: string,): Error {
  return new SendBackOptionsError(message,);
}

/**
 Describes one option for the checks that refuse it.

 @param value - the option's value as the parser read it

 @param name - the option's name, without the dashes

 @returns what a reader of an option needs to refuse it

 @example
 ```ts
 const option = optionOf({ value: 'a', name: 'name', },);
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
    usage: SEND_BACK_USAGE,
    errorOf: sendBackOptionsErrorOf,
  };
}

/**
 Reads an option that must be a positive whole number.

 @param value - the option's value as the parser read it

 @param name - the option's name, without the dashes

 @returns the number

 @throws SendBackOptionsError when the option is missing or not a positive whole number

 @example
 ```ts
 const number = wholeNumberOptionOf({ value: '3', name: 'run', },);
 ```
 */
function wholeNumberOptionOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): number {
  /**
   The number as requiredPositiveNumber read it.
   */
  const number = requiredPositiveNumber(optionOf({
    value,
    name,
  },),);
  if (!Number.isInteger(number,)) {
    throw sendBackOptionsErrorOf(`--${name} must be a whole number; it was "${String(number,)}".\nUsage: ${SEND_BACK_USAGE}`);
  }
  return number;
}

/**
 What one run of the send-back command was asked for.
 */
export type SendBackOptions = {
  /**
   The run's full name.
   */
  readonly name: string;

  /**
   The new attempt's number.
   */
  readonly newRunNumber: number;

  /**
   The brief file whose title and task the whole brief is made from, or nothing for the turn-cap continuation.
   */
  readonly briefFile?: string;

  /**
   Whether the caller asked for the turn-cap continuation brief.
   */
  readonly turnCapContinue: boolean;

  /**
   The folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   The checkout the agent's branch belongs to, or nothing for the one this command runs in.
   */
  readonly checkoutFolder?: string;

  /**
   The state folder holding the session's keys and handled files, read from the session's default when the caller names none.
   */
  readonly stateFolder: string;

  /**
   The branch the caller named for a run whose branch no record holds.
   */
  readonly branch?: string;

  /**
   The cap the new attempt gets, or nothing to size it from the runs.
   */
  readonly turnCap?: number;
};

/**
 Reads the command line.

 @param commandLine - arguments after the program name

 @returns what the run was asked for

 @throws SendBackOptionsError when an option is unknown, missing or unusable

 @example
 ```ts
 const options = parseSendBackOptions(['--name=a', '--run=2', '--turn-cap-continue',],);
 ```
 */
export function parseSendBackOptions(commandLine: readonly string[],): SendBackOptions {
  try {
    /**
     What Node's own parser read.
     */
    const { values, } = parseCommandLine({
      commandLine,
      options: {
        name: { type: 'string', },
        run: { type: 'string', },
        brief: { type: 'string', },
        branch: { type: 'string', },
        'turn-cap-continue': { type: 'boolean', },
        'runs-folder': { type: 'string', },
        'checkout-folder': { type: 'string', },
        'state-folder': { type: 'string', },
        'turn-cap': { type: 'string', },
      },
      usage: SEND_BACK_USAGE,
      errorOf: sendBackOptionsErrorOf,
    },);
    /**
     The run's full name.
     */
    const name = requiredText(optionOf({
      value: values.name,
      name: 'name',
    },),);
    /**
     The new attempt's number.
     */
    const newRunNumber = wholeNumberOptionOf({
      value: values.run,
      name: 'run',
    },);
    /**
     Whether the caller asked for the turn-cap continuation brief.
     */
    const turnCapContinue = values['turn-cap-continue'] === true;
    if (turnCapContinue && (values.brief !== undefined)) {
      throw sendBackOptionsErrorOf(`--brief and --turn-cap-continue name two briefs, and a send-back sends one.\nUsage: ${SEND_BACK_USAGE}`);
    }
    if ((!turnCapContinue) && (values.brief === undefined)) {
      throw sendBackOptionsErrorOf(`--brief or --turn-cap-continue is required.\nUsage: ${SEND_BACK_USAGE}`);
    }
    return {
      name,
      newRunNumber,
      ...((values.brief === undefined) ? {} : { briefFile: requiredText(optionOf({
        value: values.brief,
        name: 'brief',
      },),), }),
      turnCapContinue,
      ...((values.branch === undefined) ? {} : { branch: requiredText(optionOf({
        value: values.branch,
        name: 'branch',
      },),), }),
      runsFolder: (values['runs-folder'] === undefined)
        ? join(
          homedir(),
          ...DEFAULT_RUNS_FOLDER_IN_HOME,
        )
        : requiredText(optionOf({
          value: values['runs-folder'],
          name: 'runs-folder',
        },),),
      ...((values['checkout-folder'] === undefined) ? {} : { checkoutFolder: requiredText(optionOf({
        value: values['checkout-folder'],
        name: 'checkout-folder',
      },),), }),
      stateFolder: (values['state-folder'] === undefined)
        ? join(
          homedir(),
          ...DEFAULT_STATE_FOLDER_IN_HOME,
        )
        : requiredText(optionOf({
          value: values['state-folder'],
          name: 'state-folder',
        },),),
      ...((values['turn-cap'] === undefined) ? {} : { turnCap: wholeNumberOptionOf({
        value: values['turn-cap'],
        name: 'turn-cap',
      },), }),
    };
  }
  catch (error) {
    if (error instanceof SendBackOptionsError) {
      throw error;
    }
    throw new SendBackOptionsError(
      `${String(error,)}\nUsage: ${SEND_BACK_USAGE}`,
      { cause: error, },
    );
  }
}
