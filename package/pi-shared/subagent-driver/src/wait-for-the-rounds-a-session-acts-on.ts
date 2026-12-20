#!/usr/bin/env node
/**
 `wait-for-the-rounds-a-session-acts-on`: waits, bounded, for the rounds a session must act on, and prints one line for each that
 came true, naming the round it fired for. See `README.md` for the kinds of item it reads.

 Agent messages do not wake a session after a turn has ended, so what it must act on is waited for by one bounded command that ends
 at a terminal state. It starts, stops and merges nothing.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  environmentForTheChild,
  refuseWhenStartedByItself,
} from './a-round-tool-that-starts-another.ts';
import { runCommandEndingWithItsProcessGroup, } from './a-command-that-ends-with-its-process-group.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { millisecondsLeftUntil, } from './deadline.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { endingOfANewestRun, } from './ending-of-a-rounds-newest-run.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  requiredNonNegativeSeconds,
  requiredPositiveNumber,
} from './required-option-values.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  attemptsOfARun,
  isThere,
} from './newest-finished-run-of-a-name.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import {
  branchInPrompt,
  itemsOf,
  mergeAfterLogCallOf,
  mergeLogCallOf,
  mergeOfBranch,
  nothingCameTrueLineOf,
  waitForTheRounds,
} from './rounds-that-merged.ts';
import { SUMMARY_FILE_NAME, } from './runs-that-ended-since.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'wait-for-the-rounds-a-session-acts-on';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `${COMMAND} --bound-seconds=<n> --item=<kind>:<text> [--item=<kind>:<text>]... [--runs-folder=<folder>] [--period-seconds=<n>]`;

/**
 The seconds between two looks. Sixty is the session's own pause, kept as it was: a run's summary and a merge are both written once,
 and a session acting on either within a minute is soon enough for work that takes hours.
 */
export const PERIOD_SECONDS = 60;

/**
 The option that names how long the wait may take.
 */
const BOUND_OPTION = '--bound-seconds=';

/**
 The option that names one item, which may be given more than once.
 */
const ITEM_OPTION = '--item=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the seconds between two looks.
 */
const PERIOD_OPTION = '--period-seconds=';

/**
 A command line this command cannot use.
 */
class WaitOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'WaitOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw waitOptionsErrorOf('--bound-seconds is required.',);
 ```
 */
function waitOptionsErrorOf(message: string,): Error {
  return new WaitOptionsError(message,);
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

refuseWhenStartedByItself({
  command: COMMAND,
  environment: env,
},);

/**
 The words this run of the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    'bound-seconds': { type: 'string', },
    item: {
      type: 'string',
      multiple: true,
    },
    'runs-folder': { type: 'string', },
    'period-seconds': { type: 'string', },
  },
  usage: USAGE,
  errorOf: waitOptionsErrorOf,
},);

/**
 How long the wait may take, as the caller wrote it.
 */
const boundGiven = optionIn({
  commandLine: words,
  option: BOUND_OPTION,
},);

if (boundGiven === '') {
  throw waitOptionsErrorOf(`--bound-seconds is required.\nUsage: ${USAGE}`);
}

/**
 How long the wait may take.
 */
const boundSeconds = requiredNonNegativeSeconds({
  value: boundGiven,
  name: 'bound-seconds',
  usage: USAGE,
  errorOf: waitOptionsErrorOf,
},);

/**
 The items the wait names.
 */
const items = itemsOf({
  items: words
    .filter(function namesAnItem(word,) {
      return word.startsWith(ITEM_OPTION,);
    },)
    .map(function textOf(word,) {
      return word.slice(ITEM_OPTION.length,);
    },),
},);

if (items.length === 0) {
  throw waitOptionsErrorOf(`--item names nothing to wait for.\nUsage: ${USAGE}`);
}

/**
 The folder the runs live in.
 */
const runsFolder = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},) || join(
  homedir(),
  ...DEFAULT_RUNS_FOLDER_IN_HOME,
);

/**
 The seconds between two looks.
 */
const periodGiven = optionIn({
  commandLine: words,
  option: PERIOD_OPTION,
},);

/**
 The period, as seconds.
 */
const periodSeconds = (periodGiven === '')
  ? PERIOD_SECONDS
  : requiredPositiveNumber({
    value: periodGiven,
    name: 'period-seconds',
    usage: USAGE,
    errorOf: waitOptionsErrorOf,
  },);

/**
 When this wait's bound runs out, which bounds every git call inside it as well.
 */
const deadline = Date.now() + (boundSeconds * MILLISECONDS_PER_SECOND);

/**
 The checkout the command was run in.
 */
const checkoutFolder = await checkoutFolderOf({ from: process.cwd(), },);

/**
 The environment every git call is given.
 */
const childEnvironment = environmentForTheChild({
  command: COMMAND,
  environment: env,
},);

/**
 Runs one git log and hands back what it printed, when it answered.

 @param call - the program and its words

 @returns what it printed, or nothing when it did not answer
 */
async function logged({ call, }: {
  readonly call: {
    readonly command: string;
    readonly words: readonly string[];
  };
},): Promise<{ readonly shown?: string }> {
  /**
   How much of this wait's bound is left for this call.
   */
  const timeoutMilliseconds = millisecondsLeftUntil(deadline,);
  if (timeoutMilliseconds === 0) {
    return {};
  }
  /**
   What the command printed.
   */
  const answered = await runCommandEndingWithItsProcessGroup({
    ...call,
    folder: checkoutFolder,
    environment: childEnvironment,
    timeoutMilliseconds,
  },);
  return (answered.status === 0) ? { shown: answered.stdout, } : {};
}

/**
 The branch each round's prompt names, kept once read.
 */
const branches = new Map<string, string>();

/**
 Reads the branch one round's prompt names.

 @param name - the round's name, or the start of it

 @returns the branch, or nothing when no prompt of that round names one
 */
async function branchOf({ name, }: { readonly name: string },): Promise<{ readonly branch?: string }> {
  /**
   The branch read before, when this round was read before.
   */
  const read = branches.get(name,);
  if (read !== undefined) {
    return { branch: read, };
  }
  /**
   The runs folder's entries.
   */
  const entries = await readdir(runsFolder,);
  /* oxlint-disable eslint/no-await-in-loop -- one prompt after another, because the first that names a branch is the answer. See
     doc/lint/sequential-awaits.md. */
  for (const prompt of entries
    .filter(function isAPromptOfThisRound(entry,) {
      return entry.startsWith(name,) && entry.endsWith('-prompt.md',)
        && (!entry.includes('-resume-',));
    },)
    .toSorted()) {
    /**
     The branch its text names.
     */
    const branch = branchInPrompt({
      prompt: await readOrdinaryFile(join(
        runsFolder,
        prompt,
      ),),
    },);
    if (branch.branch !== undefined) {
      branches.set(
        name,
        branch.branch,
      );
      return { branch: branch.branch, };
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {};
}

/**
 What the wait ended with.
 */
const ending = await waitForTheRounds({
  items,
  reads: {
    branchOf: async function branchOfPrefix(prefix,) {
      return await branchOf({ name: prefix, },);
    },
    mergesOf: async function mergesOfBranch(branch,) {
      await logged({ call: {
        command: 'git',
        words: [
          'fetch',
          'origin',
        ],
      }, },);
      /**
       What the log printed.
       */
      const { shown, } = await logged({ call: mergeLogCallOf({ branch, },), },);
      return (shown === undefined) ? {} : mergeOfBranch({ logOutput: shown, },);
    },
    mergesAfterOf: async function mergesAfterBranch(
      branch,
      earlier,
    ) {
      /**
       What the log printed.
       */
      const { shown, } = await logged({ call: mergeAfterLogCallOf({
        branch,
        earlier,
      },), },);
      /**
       The merge it names, when it named one.
       */
      const merge = (shown ?? '').trim();
      return (merge === '') ? {} : { merge, };
    },
    summariesOf: async function summariesOfRound(name,) {
      /**
       The runs folder's entries.
       */
      const entries = await readdir(runsFolder,);
      /**
       How many of that round's run folders hold a summary.
       */
      const counting = await Promise.all(entries
        .filter(function isARunOfThisRound(entry,) {
          return entry.startsWith(`${name}-`,) && isDigitsOnly(entry.slice(name.length + 1,),);
        },)
        .map(async function hasSummary(entry,) {
          try {
            await readOrdinaryFile(join(
              runsFolder,
              entry,
              SUMMARY_FILE_NAME,
            ),);
            return 1;
          }
          catch (error) {
            // A run folder of that round with no summary is a run still going, which is what this count leaves out.
            if (errorCodeOf(error,) === 'ENOENT') {
              return 0;
            }
            throw error;
          }
        },));
      return counting.reduce<number>(
        function total(
          count,
          one,
        ) {
          return count + one;
        },
        0,
      );
    },
    endingOf: async function endingOfTheNewestRun(name,) {
      /**
       The newest run folder of that round, which is the attempt that says where the round stands.
       */
      const newest = (await attemptsOfARun({
        runsFolder,
        runName: name,
      },)).at(0,);
      if (newest === undefined) {
        return {};
      }
      /**
       The summary that run left, when it left one.
       */
      const summaryPath = join(
        runsFolder,
        newest.folder,
        SUMMARY_FILE_NAME,
      );
      // A round whose newest run has not ended has nothing to answer, even though an earlier run of it finished: its own name is
      // the round resumed, and the summary of the run before it says where the round stood then, not now.
      if (!await isThere(summaryPath,)) {
        return {};
      }
      return endingOfANewestRun({
        summaryShown: await readOrdinaryFile(summaryPath,),
        summaryPath,
      },);
    },
  },
  boundSeconds,
  periodMilliseconds: periodSeconds * MILLISECONDS_PER_SECOND,
  untilAll: false,
  now: Date.now,
  wait: async function waitFor(milliseconds,) {
    await wait(milliseconds,);
  },
},);

if (ending.lines
  .length
  === 0) {
  process.stdout
    .write(`${nothingCameTrueLineOf({
      items: items.length,
      boundSeconds,
    },)}\n`,);
  process.exitCode = 1;
  process.exit(1,);
}

for (const line of ending.lines) {
  process.stdout
    .write(`${line}\n`,);
}
