#!/usr/bin/env node
/**
 `hold-a-batch-until-every-named-round-has-merged`: waits, bounded, until the branch of every round it names is merged on
 `origin/main`, then puts the batch into the waiting folder of the starter of held batches, where that unit takes it in its order.
 See `README.md` for the options.

 It starts nothing: a batch it releases starts at the next pass of the starter. A round that ended without merging does not release
 the hold, because nothing is merged for it; a round whose prompt names no branch is refused rather than waited on for ever.

 @module
 */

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
import { holdBatch, } from './held-batches.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  requiredNonNegativeSeconds,
  requiredPositiveNumber,
  requiredText,
} from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  RoundBranchError,
  branchInPrompt,
  itemsOf,
  mergeLogCallOf,
  mergeOfBranch,
  waitForTheRounds,
} from './rounds-that-merged.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import { entriesOrNothingIn, } from './newest-finished-run-of-a-name.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'hold-a-batch-until-every-named-round-has-merged';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `${COMMAND} --order=<n> --batch=<name> --round=<text> [--round=<text>]... --waiting-folder=<folder> [--runs-folder=<folder>] [--bound-seconds=<n>] [--period-seconds=<n>]`;

/**
 The seconds between two reads of `origin/main`. A hundred and twenty is the session's own pause, kept as it was: a merge lands
 within minutes of the round's last commit, and a queue that reads more often only costs a fetch.
 */
export const PERIOD_SECONDS = 120;

/**
 The seconds a hold may last when the caller names none: a day, which is the longest a run's unit may last, so a hold that outlives
 its round is a hold nobody is waiting for.
 */
export const BOUND_SECONDS = 86_400;

/**
 The option that names the order the batch is held at.
 */
const ORDER_OPTION = '--order=';

/**
 The option that names the batch list.
 */
const BATCH_OPTION = '--batch=';

/**
 The option that names one round whose merge is waited for, which may be given more than once.
 */
const ROUND_OPTION = '--round=';

/**
 The option that names the waiting folder of the starter of held batches.
 */
const WAITING_FOLDER_OPTION = '--waiting-folder=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names how long the hold may last.
 */
const BOUND_OPTION = '--bound-seconds=';

/**
 The option that names the seconds between two reads of `origin/main`.
 */
const PERIOD_OPTION = '--period-seconds=';

/**
 A command line this command cannot use.
 */
class HoldOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'HoldOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw holdOptionsErrorOf('--batch is required.',);
 ```
 */
function holdOptionsErrorOf(message: string,): Error {
  return new HoldOptionsError(message,);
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
    order: { type: 'string', },
    batch: { type: 'string', },
    round: {
      type: 'string',
      multiple: true,
    },
    'waiting-folder': { type: 'string', },
    'runs-folder': { type: 'string', },
    'bound-seconds': { type: 'string', },
    'period-seconds': { type: 'string', },
  },
  usage: USAGE,
  errorOf: holdOptionsErrorOf,
},);

/**
 Reads an option that must be there, with this command's usage.

 @param option - the option, with its equals sign

 @param name - the option's name, without the dashes, for the message

 @returns the option's text

 @throws HoldOptionsError when the option is missing or empty
 */
function requiredOptionOf({
  option,
  name,
}: {
  readonly option: string;
  readonly name: string;
}): string {
  return requiredText({
    value: optionIn({
      commandLine: words,
      option,
    },),
    name,
    usage: USAGE,
    errorOf: holdOptionsErrorOf,
  },);
}

/**
 The order the batch is held at.
 */
const order = requiredOptionOf({
  option: ORDER_OPTION,
  name: 'order',
},);

/**
 The batch list's name.
 */
const batch = requiredOptionOf({
  option: BATCH_OPTION,
  name: 'batch',
},);

/**
 The rounds whose merges are waited for.
 */
const rounds = words
  .filter(function namesARound(word,) {
    return word.startsWith(ROUND_OPTION,);
  },)
  .map(function textOf(word,) {
    return word.slice(ROUND_OPTION.length,);
  },);

if (rounds.length === 0) {
  throw holdOptionsErrorOf(`--round names no round, so there is nothing to wait for.\nUsage: ${USAGE}`);
}

/**
 The waiting folder of the starter of held batches.
 */
const waitingFolder = requiredOptionOf({
  option: WAITING_FOLDER_OPTION,
  name: 'waiting-folder',
},);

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
 How long the hold may last, in seconds.
 */
const boundGiven = optionIn({
  commandLine: words,
  option: BOUND_OPTION,
},);

/**
 The bound, as seconds.
 */
const boundSeconds = (boundGiven === '')
  ? BOUND_SECONDS
  : requiredNonNegativeSeconds({
    value: boundGiven,
    name: 'bound-seconds',
    usage: USAGE,
    errorOf: holdOptionsErrorOf,
  },);

/**
 The seconds between two reads of `origin/main`.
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
    errorOf: holdOptionsErrorOf,
  },);

/**
 When this hold's bound runs out, which bounds every git call inside it as well.
 */
const deadline = Date.now() + (boundSeconds * MILLISECONDS_PER_SECOND);

/**
 The checkout the command was run in, which every git call is made in.
 */
const checkoutFolder = await checkoutFolderOf({ from: process.cwd(), },);

/**
 The environment every git call is given, which names this command as the one that started nothing.
 */
const childEnvironment = environmentForTheChild({
  command: COMMAND,
  environment: env,
},);

/**
 Reads the branch one round's prompt names.

 @param name - the round's name, as the caller began it

 @returns the branch

 @returns the branch the round's work is on

 @throws RoundBranchError when no prompt of that round names a branch
 */
async function branchOf({ name, }: { readonly name: string },): Promise<{ readonly branch: string }> {
  /**
   The runs folder's entries.
   */
  const entries = await entriesOrNothingIn(runsFolder,);
  /**
   The prompt files of that round, the resumed ones left out: a resume's prompt names the same branch, and which of the two is read
   changes nothing.
   */
  const prompts = entries
    .filter(function isAPromptOfThisRound(entry,) {
      return entry.startsWith(name,) && entry.endsWith('-prompt.md',)
        && (!entry.includes('-resume-',));
    },)
    .toSorted();
  /* oxlint-disable eslint/no-await-in-loop -- one prompt after another, because the first that names a branch is the answer. See
     doc/lint/sequential-awaits.md. */
  for (const prompt of prompts) {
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
      return { branch: branch.branch, };
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  // The line a prompt writes is the one this reads, so the message quotes it with the branch's place shown.
  throw new RoundBranchError(
    `no prompt in ${runsFolder} names a branch for ${name}, so the merge of its work cannot be waited for. Every prompt of a round writes a line that names its branch between two backticks, and none of this round's prompts holds one.`,
  );
}

/**
 Reads the newest merge of one branch on `origin/main`.

 @param branch - the branch

 @returns the merge commit's hash, or nothing when it has not merged
 */
async function mergesOf({ branch, }: { readonly branch: string },): Promise<{ readonly merge?: string }> {
  /**
   How much of this hold's bound is left for this call.
   */
  const timeoutMilliseconds = millisecondsLeftUntil(deadline,);
  if (timeoutMilliseconds === 0) {
    return {};
  }
  /**
   What `git log` printed.
   */
  const logged = await runCommandEndingWithItsProcessGroup({
    ...mergeLogCallOf({ branch, },),
    folder: checkoutFolder,
    environment: childEnvironment,
    timeoutMilliseconds,
  },);
  return (logged.status === 0) ? mergeOfBranch({ logOutput: logged.stdout, },) : {};
}

/**
 Fetches `origin`, so the merges read are the merges that stand now.

 @returns whether the fetch answered
 */
async function fetchOrigin(): Promise<boolean> {
  /**
   How much of this hold's bound is left for this call.
   */
  const timeoutMilliseconds = millisecondsLeftUntil(deadline,);
  if (timeoutMilliseconds === 0) {
    return false;
  }
  /**
   What the fetch answered.
   */
  const fetched = await runCommandEndingWithItsProcessGroup({
    command: 'git',
    words: [
      'fetch',
      'origin',
    ],
    folder: checkoutFolder,
    environment: childEnvironment,
    timeoutMilliseconds,
  },);
  return fetched.status === 0;
}

/**
 The items this hold waits on, each a merge of one of its rounds.
 */
const items = itemsOf({
  items: rounds.map(function asMerge(round,) {
    return `merged:${round}`;
  },),
},);

process.stdout
  .write(`the batch ${batch} waits for the merges of ${String(rounds.length,)} rounds\n`,);

/**
 What the wait ended with.
 */
const ending = await waitForTheRounds({
  items,
  reads: {
    branchOf: async function branchOfName(name,) {
      return await branchOf({ name, },);
    },
    mergesOf: async function mergesOfBranch(branch,) {
      await fetchOrigin();
      return await mergesOf({ branch, },);
    },
    /* oxlint-disable-next-line require-await -- the seam answers what a wait of this kind reads, and this command names merges
       only: it answers a resolved nothing rather than refusing the wait it is not part of. */
    mergesAfterOf: async function neverAsked() {
      // A hold names merges and nothing else, so this is never asked; it answers nothing rather than refusing the wait it is not
      // part of. It is no async function: a promise of nothing is a promise nobody awaits.
      return {};
    },
    /* oxlint-disable-next-line require-await -- the seam answers a count, and a hold reads no summary: zero is what it would
       read of a round that has no run. */
    summariesOf: async function neverAsked() {
      return 0;
    },
    /* oxlint-disable-next-line require-await -- the seam answers how a run ended, and a hold names merges only: nothing is what it
       would read of a round with no run that has ended. */
    endingOf: async function neverAsked() {
      return {};
    },
  },
  boundSeconds,
  periodMilliseconds: periodSeconds * MILLISECONDS_PER_SECOND,
  untilAll: true,
  now: Date.now,
  wait: async function waitFor(milliseconds,) {
    await wait(milliseconds,);
  },
},);

for (const line of ending.lines) {
  process.stdout
    .write(`${line}\n`,);
}

if (ending.silent
  .length
  > 0) {
  process.stderr
    .write(`the batch ${batch} is not held: ${ending.silent
      .join(', ')} did not merge before the bound of ${String(boundSeconds,)} seconds, so nothing starts for it.\n`,);
  process.exitCode = 1;
  process.exit(1,);
}

await holdBatch({
  folder: waitingFolder,
  order,
  batch,
},);

process.stdout
  .write(`the batch ${batch} is held at order ${order}\n`,);
