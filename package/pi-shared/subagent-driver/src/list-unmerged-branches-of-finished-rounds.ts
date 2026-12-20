#!/usr/bin/env node
/**
 `list-unmerged-branches-of-finished-rounds`: prints every finished round whose branch no merge on `origin/main` names, so a
 session that must merge a night's work reads one list rather than guessing which branches are still out. See `README.md` for the
 options.

 A round is finished once one of its run folders holds a summary; its branch is the one its own prompt names, which is the file the
 launcher handed it. Nothing here starts, ends or merges anything, and the one thing it changes is the refs a fetch of `origin`
 writes.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { argv, } from 'node:process';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import {
  attemptsOfARun,
  isThere,
  SUMMARY_FILE_NAME,
} from './newest-finished-run-of-a-name.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import {
  branchInPrompt,
  mergeLogCallOf,
  mergeOfBranch,
} from './rounds-that-merged.ts';
import {
  noBranchLineOf,
  unmergedBranchesOf,
  unmergedLineOf,
} from './unmerged-branches-of-finished-rounds.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name.
 */
const COMMAND = 'list-unmerged-branches-of-finished-rounds';

/**
 The command's command line, for the error message.
 */
const USAGE = `${COMMAND} [--runs-folder=<folder>] [--checkout-folder=<folder>]`;

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the checkout every git call is made in.
 */
const CHECKOUT_FOLDER_OPTION = '--checkout-folder=';

/**
 A command line the command cannot use.
 */
class UnmergedListingOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'UnmergedListingOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with
 */
function unmergedListingOptionsErrorOf(message: string,): Error {
  return new UnmergedListingOptionsError(message,);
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

/**
 The words the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    'runs-folder': { type: 'string', },
    'checkout-folder': { type: 'string', },
  },
  usage: USAGE,
  errorOf: unmergedListingOptionsErrorOf,
},);

/**
 The options this command reads, each with its equals sign.
 */
const READ_OPTIONS: readonly string[] = [
  RUNS_FOLDER_OPTION,
  CHECKOUT_FOLDER_OPTION,
];

/**
 The words that begin with dashes and name no option this command reads.
 */
const foreignOptions = words.filter(function isForeign(word,) {
  return word.startsWith('--',) && (!READ_OPTIONS.some(function startsWithIt(option,) {
    return word.startsWith(option,);
  },));
},);
if (foreignOptions.length > 0) {
  throw new UnmergedListingOptionsError(
    `${COMMAND} reads --runs-folder and --checkout-folder and nothing else, and it was given ${foreignOptions.join(' ',)}.\n`
      + `Usage: ${USAGE}`,
  );
}

/**
 The folder the runs live in, which is the coordinator's own under the home directory unless the caller names one.
 */
const runsFolder = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},) || join(
  homedir(),
  ...DEFAULT_RUNS_FOLDER_IN_HOME,
);

/**
 The checkout the caller named, or empty text when it named none.
 */
const checkoutGiven = optionIn({
  commandLine: words,
  option: CHECKOUT_FOLDER_OPTION,
},);
/**
 The checkout every git call is made in, which is the one the command was run in unless the caller names another.
 */
const checkoutFolder = (checkoutGiven === '')
  ? await checkoutFolderOf({ from: process.cwd(), },)
  : checkoutGiven;

/**
 Reads the branch a round's own prompt names.

 @param round - the round's name

 @returns the branch, or nothing when no prompt of that round names one
 */
async function branchOf({ round, }: { readonly round: string },): Promise<{ readonly branch?: string }> {
  /**
   The runs folder's entries.
   */
  const entries = await readdir(runsFolder,);
  /**
   The prompts of that round, the resumed ones left out: a resume's prompt names the same branch as the prompt it resumes.
   */
  const prompts = entries
    .filter(function isAPromptOfThisRound(entry,) {
      return entry.startsWith(round,) && entry.endsWith('-prompt.md',)
        && (!entry.includes('-resume-',));
    },)
    .toSorted();
  // One prompt after another, because the first that names a branch is the answer.
  /* oxlint-disable eslint/no-await-in-loop -- see the reason above; doc/lint/sequential-awaits.md. */
  for (const prompt of prompts) {
    /**
     The branch its text names.
     */
    const { branch } = branchInPrompt({
      prompt: await readOrdinaryFile(join(
        runsFolder,
        prompt,
      ),),
    },);
    if (branch !== undefined) {
      return { branch, };
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {};
}

/**
 Reads how many of a round's run folders hold a summary.

 @param round - the round's name

 @returns the count, which is zero for a round no run folder of is there
 */
async function summariesOf({ round, }: { readonly round: string },): Promise<number> {
  /**
   Every attempt of that round's name, newest first.
   */
  const attempts = await attemptsOfARun({
    runsFolder,
    runName: round,
  },);
  /**
   Whether each attempt holds a summary, asked all at once: two attempts are different folders, so neither answer waits on the
   other.
   */
  const held = await Promise.all(attempts.map(function ofAttempt(attempt,) {
    return isThere(join(
      runsFolder,
      attempt.folder,
      SUMMARY_FILE_NAME,
    ),);
  },));
  return held.filter(function holdsASummary(sum,) {
    return sum;
  },)
    .length;
}

/**
 Reads the newest merge of one branch on `origin/main`.

 @param branch - the branch

 @returns the merge commit's hash, or nothing when no merge names it
 */
async function mergeOf({ branch, }: { readonly branch: string },): Promise<{ readonly merge?: string }> {
  /**
   What `git log` printed.
   */
  const logged = await runCommandWithChildProcess({
    ...mergeLogCallOf({ branch, },),
    folder: checkoutFolder,
  },);
  return (logged.status === 0) ? mergeOfBranch({ logOutput: logged.stdout, },) : {};
}

/**
 What the fetch of `origin` answered, so a listing read from a stale `origin/main` says which fetch left it there.
 */
const fetched = await runCommandWithChildProcess({
  command: 'git',
  words: [
    'fetch',
    'origin',
  ],
  folder: checkoutFolder,
},);

/**
 The entries of the runs folder, which hold the rounds' prompts and their run folders.
 */
const entries = await readdir(runsFolder,);

/**
 The branches of finished rounds the integration lacks, the rounds no prompt names a branch for, and how many rounds finished.
 */
const listed = await unmergedBranchesOf({
  prompts: entries,
  branchOf: async function readBranch(round,) {
    return await branchOf({ round, },);
  },
  summariesOf: async function countSummaries(round,) {
    return await summariesOf({ round, },);
  },
  mergeOf: async function readMerge(branch,) {
    return await mergeOf({ branch, },);
  },
},);

if (fetched.status !== 0) {
  process.stderr
    .write(`git fetch origin answered ${String(fetched.status,)}: ${fetched.stderr
      .trim()
      .split('\n',)
      .at(-1,)
      ?? ''}, so origin/main is read as the last fetch left it\n`,);
}
for (const unmerged of listed.unmerged) {
  process.stdout
    .write(`${unmergedLineOf(unmerged,)}\n`,);
}
for (const round of listed.noBranch) {
  process.stderr
    .write(`${noBranchLineOf(round,)}\n`,);
  process.exitCode = 1;
}
process.stdout
  .write(`${String(listed.unmerged
    .length,)} of ${String(listed.finished,)} finished rounds have a branch no merge on `
    + `origin/main names\n`,);
