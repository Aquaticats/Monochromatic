#!/usr/bin/env node
/**
 `next-free-machine-prefix`: prints the next prefix a wrapper round's machines may carry, then one line naming what was read. See
 `README.md` for the options.

 The prefix stands alone on the first line, so a session's own script reads it with `head --lines=1`; the second line is what says
 the command went to the runs folder and to `origin/main`'s tree, and how much each one kept out of the walk. A place that could not
 be read is one line naming what was read and what could not be, and a nonzero status: a tree nobody read is never "no label of that
 prefix".

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  cwd,
  stderr,
  stdout,
} from 'node:process';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import {
  answerLineOf,
  firstFreePrefix,
  isASeries,
  PREFIX_FIRST_LETTERS_IN_HABIT_ORDER,
  prefixesInTheRunsFolder,
  prefixesInTheTreeOfMain,
} from './the-next-free-machine-prefix.ts';
import { optionIn, } from './option-in.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  'next-free-machine-prefix [--series=<letters>] [--runs-folder=<folder>] [--checkout-folder=<folder>]';

/**
 The option that names the first letters of the walk, in the order to walk them.
 */
const SERIES_OPTION = '--series=';

/**
 The option that names the folder the driver writes one run folder per run into.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the checkout git is asked in.
 */
const CHECKOUT_FOLDER_OPTION = '--checkout-folder=';

/**
 A command line this command cannot use.
 */
export class MachinePrefixOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'MachinePrefixOptionsError';
}

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: mise appends a word its task's usage spec does not claim to the task's text, and `--help` is
// mise's own flag, so this is the only place it can land.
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

/**
 Says one stop as a line of its own, keeping whatever was thrown on one line so a reader of a log sees one failure and where it was.

 @param caught - what was thrown

 @returns the line to write, without its line ending

 @example
 ```ts
 const line = stopLineOf(new Error('git grep ended 128'),);
 ```
 */
function stopLineOf(caught: unknown,): string {
  /**
   What was thrown, as one line.
   */
  const said = ((typeof caught) === 'object') && (caught !== null) && ('message' in caught)
    && ((typeof caught.message) === 'string')
    ? caught.message
    : String(caught,);
  return said.replaceAll('\n', ' ',);
}

/**
 Answers the command line's own refusal: one line naming the option and this command's usage.

 @param reason - what is wrong with the command line

 @returns the error this command answers with

 @example
 ```ts
 throw new MachinePrefixOptionsError('--series must be...',);
 ```
 */
function optionsErrorOf(reason: string,): Error {
  return new MachinePrefixOptionsError(`${reason} Usage: ${USAGE}`,);
}

/**
 What one run of the command answers, before it is written out.
 */
type Answer = {
  /**
   The prefix the walk may hand out.
   */
  readonly prefix: string;

  /**
   The line that follows it.
   */
  readonly line: string;
};

/**
 Walks the series to the first prefix no place names, reading every place first.

 @returns the prefix and the line that follows it

 @throws MachinePrefixUnreadableError when a place could not be read

 @example
 ```ts
 const answered = await answerOf({ words: ['--series=qa',], },);
 ```
 */
async function answerOf({ words: given, }: { readonly words: readonly string[] },): Promise<Answer> {
  /**
   The series the caller named, or the session's habit when the caller named none.
   */
  const seriesGiven = optionIn({
    commandLine: given,
    option: SERIES_OPTION,
  },);
  if ((seriesGiven !== '') && (!isASeries(seriesGiven,))) {
    throw optionsErrorOf(
      `--series must be one or more letters a to z, in the order to walk them; it was "${seriesGiven}".`,
    );
  }
  /**
   The first letters this walk runs, in order.
   */
  const series = (seriesGiven === '')
    ? PREFIX_FIRST_LETTERS_IN_HABIT_ORDER
    : seriesGiven;
  /**
   The folder the runs live in.
   */
  const runsFolder = optionIn({
    commandLine: given,
    option: RUNS_FOLDER_OPTION,
  },) || join(
    homedir(),
    ...DEFAULT_RUNS_FOLDER_IN_HOME,
  );
  /**
   The checkout git is asked in.
   */
  const checkoutFolderGiven = optionIn({
    commandLine: given,
    option: CHECKOUT_FOLDER_OPTION,
  },);
  if ((checkoutFolderGiven !== '') && (!checkoutFolderGiven.startsWith('/',))) {
    throw optionsErrorOf(`--checkout-folder must be an absolute path; it was "${checkoutFolderGiven}".`,);
  }
  // A task of this package runs in the package folder, so the folder the command was started in is not the checkout: the
  // checkout is the folder above it that holds `.git`, which is the seam every command of this package reads it through.
  const checkoutFolder = (checkoutFolderGiven === '')
    ? await checkoutFolderOf({ from: cwd(), },)
    : checkoutFolderGiven;
  /**
   What the prompts of the runs folder named.
   */
  const prompts = await prefixesInTheRunsFolder(runsFolder,);
  /**
   What the labels of the tree hold.
   */
  const tree = await prefixesInTheTreeOfMain({
    run: runCommandWithChildProcess,
    checkoutFolder,
  },);
  /**
   Every prefix a place names, which the walk never hands out.
   */
  const used = new Set<string>([
    ...prompts.prefixes,
    ...tree.prefixes,
  ]);
  /**
   The walk's answer.
   */
  const walk = firstFreePrefix({
    series,
    used,
  },);
  if (walk.prefix === undefined) {
    throw new MachinePrefixOptionsError(
      `every prefix of the series ${series} is named by a prompt, a label of main's tree or the caller, and this command hands out none of them. Name another series with --series.`,
    );
  }
  return {
    prefix: walk.prefix,
    line: answerLineOf({
      prompts: prompts.prompts,
      skipped: used.size,
      labels: tree.prefixes.size,
      byPrompt: prompts.prefixes.size,
      byTree: tree.prefixes.size,
      byCaller: 0,
    },),
  };
}

try {
  /**
   What this run of the command answers.
   */
  const answered = await answerOf({ words, },);
  stdout.write(`${answered.prefix}\n${answered.line}\n`,);
}
catch (caught) {
  stderr.write(`${stopLineOf(caught,)}\n`,);
  process.exitCode = 1;
}
