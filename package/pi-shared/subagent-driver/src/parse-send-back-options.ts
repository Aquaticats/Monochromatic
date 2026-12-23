/**
 Reads the command line of `send-back-an-ended-agent`: the run name, the new attempt's number, the brief and the folders.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  DEFAULT_RUNS_FOLDER_IN_HOME,
  DEFAULT_STATE_FOLDER_IN_HOME,
} from './reviewer-of-a-change.ts';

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
     Every run value the command reads, checked in one place: the new attempt's number and turn cap are whole numbers here, as
     they have been.
     */
    const checked = checkRunSettings({
      values: {
        name: values.name,
        runNumber: values.run,
        ...((values.brief === undefined) ? {} : { briefFile: values.brief, }),
        stateFolder: (values['state-folder'] === undefined)
          ? join(
            homedir(),
            ...DEFAULT_STATE_FOLDER_IN_HOME,
          )
          : values['state-folder'],
        ...((values.branch === undefined) ? {} : { branch: values.branch, }),
        runsFolder: (values['runs-folder'] === undefined)
          ? join(
            homedir(),
            ...DEFAULT_RUNS_FOLDER_IN_HOME,
          )
          : values['runs-folder'],
        ...((values['checkout-folder'] === undefined) ? {} : { checkoutFolder: values['checkout-folder'], }),
        ...((values['turn-cap'] === undefined) ? {} : { turnCap: values['turn-cap'], }),
      },
      required: [
        'name',
        'runNumber',
        'stateFolder',
        'runsFolder',
      ],
      wholeNumbers: [
        'runNumber',
        'turnCap',
      ],
      errorOf: sendBackOptionsErrorOf,
      usage: SEND_BACK_USAGE,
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
      name: checked.name,
      newRunNumber: checked.runNumber,
      ...((checked.briefFile === undefined) ? {} : { briefFile: checked.briefFile, }),
      turnCapContinue,
      ...((checked.branch === undefined) ? {} : { branch: checked.branch, }),
      runsFolder: checked.runsFolder,
      ...((checked.checkoutFolder === undefined) ? {} : { checkoutFolder: checked.checkoutFolder, }),
      stateFolder: checked.stateFolder,
      ...((checked.turnCap === undefined) ? {} : { turnCap: checked.turnCap, }),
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
