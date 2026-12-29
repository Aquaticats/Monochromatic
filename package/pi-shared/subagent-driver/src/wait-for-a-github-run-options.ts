/**
 Reads the options of `wait-for-a-github-run`: whether the wait follows a known run number or the run covering a commit,
 the workflow and branch of a commit wait, the shared list's file, and the deadline, period and ask interval.

 @module
 */

import {
  DEFAULT_COMMIT_WAIT_BRANCH,
  DEFAULT_COMMIT_WAIT_WORKFLOW,
  isCommitHashTextOf,
} from './covering-runs-of-a-commit-wait.ts';
import {
  DEFAULT_SECONDS_BETWEEN_ASKS,
  defaultGithubRunsListFile,
} from './github-runs-list.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  type RequiredOption,
  requiredPositiveNumber,
  requiredSeconds,
  requiredText,
} from './required-option-values.ts';

/**
 The command's own name, which its usage line starts with.
 */
const COMMAND = 'wait-for-a-github-run';

/**
 The command's command line, for the error message and the help text.
 */
export const USAGE: string = [
  `${COMMAND} (--run=<id> | --commit=<hash>) --deadline-seconds=<n> [--workflow=<name>] [--branch=<name>] [--file=<file>] [--period-seconds=<n>] [--seconds-between-asks=<n>]`,
  'Use --commit=<hash> for the push run of a branch, whose own run a newer push can replace before any job starts, and --run=<id> when the run number is known.',
].join('\n',);

/**
 Seconds between two looks at the list when the caller names another none.
 */
const DEFAULT_PERIOD_SECONDS = 5;

/**
 A command line this command cannot use.
 */
export class WaitGithubRunOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'WaitGithubRunOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw waitGithubRunOptionsErrorOf('--run needs a value',);
 ```
 */
function waitGithubRunOptionsErrorOf(message: string,): Error {
  return new WaitGithubRunOptionsError(message,);
}

/**
 Describes one option for the shared readers that refuse it.

 @param value - the option's value as the parser read it

 @param name - the option's name without its leading dashes

 @returns what a reader of an option needs to refuse it

 @example
 ```ts
 const option = optionOf({ value: '123', name: 'run', });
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
    usage: USAGE,
    errorOf: waitGithubRunOptionsErrorOf,
  };
}

/**
 What this wait asks for: a known run number or the run covering a commit.
 */
export type WaitRequest =
  | {
    /**
     Whether this wait follows a known run number.
     */
    readonly mode: 'run';

    /**
     The run's number.
     */
    readonly runId: number;
  }
    | {
    /**
     Whether this wait follows the run covering a commit.
     */
      readonly mode: 'commit';

    /**
     The commit as the caller wrote it, full or short.
     */
      readonly commit: string;

    /**
     The workflow whose runs this wait follows.
     */
      readonly workflow: string;

    /**
     The branch whose runs this wait follows.
     */
      readonly branch: string;
    };

/**
 Builds the request for a known run number.

 @param runGiven - the run option as the caller wrote it

 @returns the run-number wait request

 @throws {@link WaitGithubRunOptionsError} when the value is no whole positive run number
 */
function runRequestOf(runGiven: string,): WaitRequest {
  /**
   The run's number.
   */
  const runId = requiredPositiveNumber(optionOf({
    value: runGiven,
    name: 'run',
  },),);
  if (!Number.isInteger(runId,)) {
    throw new WaitGithubRunOptionsError(`--run must be a whole run number; it was "${runGiven}".\nUsage: ${USAGE}`,);
  }
  return {
    mode: 'run',
    runId,
  };
}

/**
 Builds the request for the run covering a commit.

 @param commitGiven - the commit option as the caller wrote it

 @param workflow - the workflow whose runs the wait follows

 @param branch - the branch whose runs the wait follows

 @returns the commit wait request

 @throws {@link WaitGithubRunOptionsError} when the commit is no hexadecimal commit hash
 */
function commitRequestOf({
  commitGiven,
  workflow,
  branch,
}: {
  readonly commitGiven: string;
  readonly workflow: string;
  readonly branch: string;
},): WaitRequest {
  if (!isCommitHashTextOf({ text: commitGiven, },)) {
    throw new WaitGithubRunOptionsError(`--commit must be a full or short hexadecimal commit hash; it was "${commitGiven}".\nUsage: ${USAGE}`,);
  }
  return {
    mode: 'commit',
    commit: commitGiven,
    workflow,
    branch,
  };
}

/**
 Everything one command line of `wait-for-a-github-run` gives the wait.
 */
export type WaitOptions = {
  /**
   The run-number or commit wait to perform.
   */
  readonly request: WaitRequest;

  /**
   The shared list's file.
   */
  readonly file: string;

  /**
   How long this wait may take, in seconds.
   */
  readonly deadlineSeconds: number;

  /**
   How long to wait between two looks, in seconds.
   */
  readonly periodSeconds: number;

  /**
   Seconds between two asks of GitHub, which sets how old a list may be before nobody is renewing it.
   */
  readonly secondsBetweenAsks: number;
};

/**
 Parses the command line of one `wait-for-a-github-run` run.

 @param words - the words after the program name

 @returns the wait request and the wait's file and intervals

 @throws {@link WaitGithubRunOptionsError} when an option is unknown, lacks its value, or names no valid wait

 @example
 ```ts
 const options = waitOptionsOfWords({ words: ['--run=100', '--deadline-seconds=3600',], });
 ```
 */
export function waitOptionsOfWords({ words, }: { readonly words: readonly string[] },): WaitOptions {
  parseCommandLine({
    commandLine: words,
    options: {
      run: { type: 'string', },
      commit: { type: 'string', },
      workflow: { type: 'string', },
      branch: { type: 'string', },
      file: { type: 'string', },
      'deadline-seconds': { type: 'string', },
      'period-seconds': { type: 'string', },
      'seconds-between-asks': { type: 'string', },
    },
    usage: USAGE,
    errorOf: waitGithubRunOptionsErrorOf,
  },);
  /**
   The run option as the caller wrote it.
   */
  const runGiven = optionIn({
    commandLine: words,
    option: '--run=',
  },);
  /**
   The commit option as the caller wrote it.
   */
  const commitGiven = optionIn({
    commandLine: words,
    option: '--commit=',
  },);
  if ((runGiven !== '') && (commitGiven !== '')) {
    throw new WaitGithubRunOptionsError(`--run and --commit cannot be given together; give one of them.\nUsage: ${USAGE}`,);
  }
  if ((runGiven === '') && (commitGiven === '')) {
    throw new WaitGithubRunOptionsError(`one of --run or --commit is required; give one of them.\nUsage: ${USAGE}`,);
  }
  /**
   The workflow option as the caller wrote it.
   */
  const workflowGiven = optionIn({
    commandLine: words,
    option: '--workflow=',
  },);
  /**
   The workflow a commit wait follows.
   */
  const workflow = (workflowGiven === '')
    ? DEFAULT_COMMIT_WAIT_WORKFLOW
    : requiredText(optionOf({
      value: workflowGiven,
      name: 'workflow',
    },),);
  /**
   The branch option as the caller wrote it.
   */
  const branchGiven = optionIn({
    commandLine: words,
    option: '--branch=',
  },);
  /**
   The branch a commit wait follows.
   */
  const branch = (branchGiven === '')
    ? DEFAULT_COMMIT_WAIT_BRANCH
    : requiredText(optionOf({
      value: branchGiven,
      name: 'branch',
    },),);
  /**
   The request the caller's options name.
   */
  const request = (runGiven !== '')
    ? runRequestOf(runGiven,)
    : commitRequestOf({
      commitGiven,
      workflow,
      branch,
    },);
  /**
   The file option as the caller wrote it.
   */
  const fileGiven = optionIn({
    commandLine: words,
    option: '--file=',
  },);
  /**
   The shared list's file.
   */
  const file = (fileGiven === '')
    ? defaultGithubRunsListFile()
    : requiredText(optionOf({
      value: fileGiven,
      name: 'file',
    },),);
  /**
   The deadline-seconds option as the caller wrote it.
   */
  const deadlineGiven = optionIn({
    commandLine: words,
    option: '--deadline-seconds=',
  },);
  /**
   How long this wait may take, in seconds.
   */
  const deadlineSeconds = requiredSeconds(optionOf({
    value: deadlineGiven,
    name: 'deadline-seconds',
  },),);
  /**
   The period-seconds option as the caller wrote it.
   */
  const periodGiven = optionIn({
    commandLine: words,
    option: '--period-seconds=',
  },);
  /**
   How long to wait between two looks, in seconds.
   */
  const periodSeconds = (periodGiven === '')
    ? DEFAULT_PERIOD_SECONDS
    : requiredSeconds(optionOf({
      value: periodGiven,
      name: 'period-seconds',
    },),);
  /**
   The seconds-between-asks option as the caller wrote it.
   */
  const secondsBetweenAsksGiven = optionIn({
    commandLine: words,
    option: '--seconds-between-asks=',
  },);
  /**
   Seconds between two asks of GitHub.
   */
  const secondsBetweenAsks = (secondsBetweenAsksGiven === '')
    ? DEFAULT_SECONDS_BETWEEN_ASKS
    : requiredSeconds(optionOf({
      value: secondsBetweenAsksGiven,
      name: 'seconds-between-asks',
    },),);
  return {
    request,
    file,
    deadlineSeconds,
    periodSeconds,
    secondsBetweenAsks,
  };
}
