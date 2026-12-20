#!/usr/bin/env node
/**
 `resume-every-round-a-provider-error-ended`: names every round whose newest run a model provider's error ended, writes one resume
 prompt for each, and writes the batch list that starts them all, so that the session's loop can hand that list to a launcher. See
 `README.md` for the rule it applies and for what each line says.

 It starts nothing: the batch it names is started by the session's loop through this package's launcher, and the driver masks the
 session it resumes into a copy before Pi reads it. The prefixes of the lines it prints are the ones the loop reads: `BATCH `, and one
 line per round beginning `resumes:`, `left for a person`, `no batch entry` or `no worktree`. A pass that names no round prints one
 line of its own, so that a caller can tell such a pass from one that failed.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  stdout,
} from 'node:process';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { gitRunnerOf, } from './git-command.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { resumesOfProviderErrors, } from './the-rounds-a-provider-error-ended.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which its one lines and its help name.
 */
const COMMAND = 'resume-every-round-a-provider-error-ended';

/**
 The command's command line, for the error message.
 */
const USAGE = `${COMMAND} [--runs-folder=<folder>] [--checkout-folder=<folder>]`;

/**
 The option that names the folder the driver writes one run folder per run into.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the checkout every git call is made in.
 */
const CHECKOUT_FOLDER_OPTION = '--checkout-folder=';

/**
 The options this command reads, which are the two a caller may name.
 */
const OPTIONS: readonly string[] = [
  RUNS_FOLDER_OPTION,
  CHECKOUT_FOLDER_OPTION,
];

/**
 A command line this command cannot use.
 */
class ProviderErrorResumeOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ProviderErrorResumeOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with
 */
function providerErrorResumeOptionsErrorOf(message: string,): Error {
  return new ProviderErrorResumeOptionsError(message,);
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
 The words this run of the command was given.
 */
const words = argv.slice(2,);

parseCommandLine({
  commandLine: words,
  options: {
    'runs-folder': { type: 'string', },
    'checkout-folder': { type: 'string', },
  },
  usage: USAGE,
  errorOf: providerErrorResumeOptionsErrorOf,
},);

/**
 The words that name no option this command reads, which are refused rather than dropped: a misspelt folder would answer for the
 session's own runs folder instead.
 */
const foreign = words.filter(function namesNoOption(word,) {
  return !OPTIONS.some(function isRead(option,) {
    return word.startsWith(option,);
  },);
},);

if (foreign.length > 0) {
  console.error(
    `${COMMAND} reads --runs-folder and --checkout-folder and nothing else, and it was given ${foreign.join(' ',)}.\nUsage: ${USAGE}`,
  );
  process.exit(1,);
}

/**
 The folder the runs live in, which is the coordinator's own under the home folder unless the caller names one.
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
 The lines this pass prints, which are the rounds it names, the rounds it leaves, and the batch list it wrote.
 */
const lines = await resumesOfProviderErrors({
  runsFolder,
  checkoutFolder,
  nowMilliseconds: Date.now(),
  run: runCommandWithChildProcess,
  git: gitRunnerOf({ run: runCommandWithChildProcess, },),
},);

for (const line of lines) {
  stdout.write(`${line}\n`,);
}
