#!/usr/bin/env node
/**
 `print-the-whole-final-message-of-a-run`: prints one finished run's whole final message, read out of the Pi session file its
 summary names, with the run's own heading above it. See `README.md` for the options.

 A session that must act on a round reads the round's report, and a round that ended without writing one leaves its report only in
 its session: the summary's own copy is cut to 900 characters, which is a head and not a report.

 Nothing here starts, signals or writes a run: it reads a summary, a session file and nothing else.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { argv, } from 'node:process';
import {
  NO_FINISHED_RUN_OF_THAT_NAME,
  newestFinishedRunOf,
} from './newest-finished-run-of-a-name.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { requiredText, } from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import {
  wholeFinalMessageOf,
  wholeMessageLinesOf,
} from './whole-final-message-of-a-run.ts';

/**
 The command's command line, for the error message.
 */
const USAGE =
  'print-the-whole-final-message-of-a-run (--run-folder=<folder> | --agent=<name>) '
    + '[--run-folder=<folder>]... [--agent=<name>]... [--runs-folder=<folder>]';

/**
 The option that names one run folder.
 */
const RUN_FOLDER_OPTION = '--run-folder=';

/**
 The option that names one agent, whose newest finished run is read.
 */
const AGENT_OPTION = '--agent=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 A command line the command cannot use.
 */
class WholeFinalMessageOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'WholeFinalMessageOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw wholeFinalMessageOptionsErrorOf('--run-folder is required.',);
 ```
 */
function wholeFinalMessageOptionsErrorOf(message: string,): Error {
  return new WholeFinalMessageOptionsError(message,);
}

/**
 Reads every word of an option that may be given more than once, in the order it was written.

 @param commandLine - arguments, as the process was given them

 @param option - option, with its equals sign

 @param name - option's name, without the leading dashes, for the message

 @returns the values, each refused when it is empty

 @example
 ```ts
 const folders = valuesOf({ commandLine: ['--run-folder=/runs/a-1',], option: '--run-folder=', name: 'run-folder' },);
 ```
 */
function valuesOf({
  commandLine,
  option,
  name,
}: {
  readonly commandLine: readonly string[];
  readonly option: string;
  readonly name: string;
}): readonly string[] {
  return commandLine.filter(function carriesTheOption(word,) {
    return word.startsWith(option,);
  },)
    .map(function valueOf(word,) {
      return requiredText({
        value: word.slice(option.length,),
        name,
        usage: USAGE,
        errorOf: wholeFinalMessageOptionsErrorOf,
      },);
    },);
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
    'run-folder': {
      type: 'string',
      multiple: true,
    },
    agent: {
      type: 'string',
      multiple: true,
    },
    'runs-folder': { type: 'string', },
  },
  usage: USAGE,
  errorOf: wholeFinalMessageOptionsErrorOf,
},);

/**
 The run folders named, in the order they were written.
 */
const runFolders = valuesOf({
  commandLine: words,
  option: RUN_FOLDER_OPTION,
  name: 'run-folder',
},);

/**
 The agents named, in the order they were written.
 */
const agents = valuesOf({
  commandLine: words,
  option: AGENT_OPTION,
  name: 'agent',
},);

if ((runFolders.length === 0) && (agents.length === 0)) {
  throw new WholeFinalMessageOptionsError(
    `--run-folder or --agent is required at least once.\nUsage: ${USAGE}`,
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
 The run folders to read, which are the ones named and then the newest finished run of each agent named.
 */
const foldersToRead: string[] = [...runFolders,];

// One agent after another, each asking the runs folder which of its runs finished last: the blocks print in the order the
// caller named them, and an agent whose runs folder cannot be listed names that agent rather than another one.
/* oxlint-disable eslint/no-await-in-loop -- see the reason above; doc/lint/sequential-awaits.md. */
for (const agent of agents) {
  /**
   The newest run of that name that finished.
   */
  const newest = await newestFinishedRunOf({
    runsFolder,
    runName: agent,
  },);
  if (newest === NO_FINISHED_RUN_OF_THAT_NAME) {
    process.stderr
      .write(`${agent}: no finished run in ${runsFolder}\n`,);
    process.exitCode = 1;
    continue;
  }
  foldersToRead.push(join(
    runsFolder,
    newest,
  ),);
}
/* oxlint-enable eslint/no-await-in-loop */

/**
 What was read of every run named, in the order the runs were named.
 */
const reads = await Promise.all(foldersToRead.map(async function readOne(runFolder,) {
  return await wholeFinalMessageOf({ runFolder, },);
},));

for (const read of reads) {
  if (read.kind === 'no-message') {
    process.stderr
      .write(`${read.line}\n`,);
    process.exitCode = 1;
    continue;
  }
  process.stdout
    .write(`${wholeMessageLinesOf({ read, },)
      .join('\n',)}\n`,);
}
