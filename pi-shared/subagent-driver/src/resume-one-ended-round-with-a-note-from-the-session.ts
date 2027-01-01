#!/usr/bin/env node
/**
 `resume-one-ended-round-with-a-note-from-the-session`: writes a round's resume prompt, which carries the session's note, and the
 batch list of one entry that resumes the round's own session. See `README.md` for the options.

 It starts nothing: the session starts the batch it names through this package's own `start-a-batch-in-its-own-unit`, and the driver
 masks the session it resumes into a copy before Pi reads it. A round whose unit answers neither "running" nor "ended" is refused
 rather than resumed: two writers on one branch is the state this command may never make.

 @module
 */

import {
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { refuseWhenStartedByItself, } from './a-round-tool-that-starts-another.ts';
import {
  newestRunNumberOf,
  resumeBatchNameOf,
  resumeEntryOf,
  resumePromptOf,
  roundStandingNow,
} from './a-resume-of-one-ended-round.ts';
import {
  batchEntriesIn,
  promptFileOf,
  type BatchEntry,
} from './batch-list.ts';
import { batchListNameOf, } from './name-of-a-batch-list.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { requiredText, } from './required-option-values.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { SUMMARY_FILE_NAME, } from './runs-that-ended-since.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import { wordCountOf, } from './words-of-a-text.ts';
import { entriesOrNothingIn, } from './newest-finished-run-of-a-name.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'resume-one-ended-round-with-a-note-from-the-session';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `${COMMAND} --round=<text> --note=<file> --slug=<slug> [--runs-folder=<folder>] [--batch-file=<file>]`;

/**
 The option that names the round, by the start of its name.
 */
const ROUND_OPTION = '--round=';

/**
 The option that names the file holding the note's body.
 */
const NOTE_OPTION = '--note=';

/**
 The option that names the slug the prompt and the batch are named with.
 */
const SLUG_OPTION = '--slug=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the batch list to write.
 */
const BATCH_FILE_OPTION = '--batch-file=';

/**
 The extension every batch list carries.
 */
const LIST_EXTENSION = '.json';

/**
 A command line this command cannot use.
 */
class ResumeOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ResumeOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw resumeOptionsErrorOf('--round is required.',);
 ```
 */
function resumeOptionsErrorOf(message: string,): Error {
  return new ResumeOptionsError(message,);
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
    round: { type: 'string', },
    note: { type: 'string', },
    slug: { type: 'string', },
    'runs-folder': { type: 'string', },
    'batch-file': { type: 'string', },
  },
  usage: USAGE,
  errorOf: resumeOptionsErrorOf,
},);

/**
 Reads an option that must be there, with this command's usage.

 @param option - the option, with its equals sign

 @param name - the option's name, without the dashes, for the message

 @returns the option's text

 @throws ResumeOptionsError when the option is missing or empty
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
    errorOf: resumeOptionsErrorOf,
  },);
}

/**
 The round, by the start of its name.
 */
const roundStart = requiredOptionOf({
  option: ROUND_OPTION,
  name: 'round',
},);

/**
 The file holding the note's body.
 */
const noteFile = requiredOptionOf({
  option: NOTE_OPTION,
  name: 'note',
},);

/**
 The slug the prompt and the batch are named with.
 */
const slug = requiredOptionOf({
  option: SLUG_OPTION,
  name: 'slug',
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
 The entries of the runs folder.
 */
const entries = await entriesOrNothingIn(runsFolder,);

/**
 The entry of the round to resume, which every batch list names once and once only.

 The name a batch list gives a resumed round is its own, so the entry of the round that ended is the one no list names as a resume.

 @returns the entry of the round that ended

 @throws ResumeOptionsError when no batch list names that round, or more than one does
 */
async function entryOfRound(): Promise<BatchEntry> {
  /**
   The lists that name this round.
   */
  const named = (await Promise.all(entries
    .filter(function isABatchList(entry,) {
      return entry.startsWith('batch-of-',) && entry.endsWith(LIST_EXTENSION,);
    },)
    .map(async function entriesIn(entry,): Promise<readonly BatchEntry[]> {
      /**
       The list as it was written.
       */
      const shown = await listTextOf({ file: join(
        runsFolder,
        entry,
      ), },);
      return batchEntriesIn({
        shown,
        listFile: entry,
      },);
    },)))
    .flat()
    .filter(function isThisRound(entry,) {
      return (entry.sessionOf === undefined)
        && entry.name
          .startsWith(roundStart,);
    },);
  if (named.length !== 1) {
    throw resumeOptionsErrorOf(
      `${String(named.length,)} batch entries name a round that begins ${roundStart}, and this resumes one: name the start of a round whose own entry stands in exactly one batch list.`,
    );
  }
  /**
   The one entry that names this round, which the count above has shown is there exactly once.
   */
  const [only] = named;
  if (only === undefined) {
    throw resumeOptionsErrorOf(`${roundStart} names no round whose own entry stands in a batch list.`,);
  }
  return only;
}

/**
 Reads a batch list's text, and answers an empty list for one that is not there.

 @param file - the list's path

 @returns its text, or an empty list
 */
async function listTextOf({ file, }: { readonly file: string },): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === 'ENOENT') {
      return '[]';
    }
    throw error;
  }
}

/**
 Says whether one finished run wrote its summary, which is what says it ended.

 @param run - the run's folder name

 @returns whether its summary is there
 */
async function wroteItsSummary({ run, }: { readonly run: string },): Promise<boolean> {
  try {
    await readOrdinaryFile(join(
      runsFolder,
      run,
      SUMMARY_FILE_NAME,
    ),);
    return true;
  }
  catch (error) {
    // A run folder with no summary is a run still going, which is why the caller refuses to resume it.
    if (errorCodeOf(error,) === 'ENOENT') {
      return false;
    }
    throw error;
  }
}

/**
 The entry of the round that ended.
 */
const entry = await entryOfRound();

/**
 The number of the round's newest run.
 */
const { number: newestRun, } = newestRunNumberOf({
  folders: entries,
  name: entry.name,
},);

if (newestRun === undefined) {
  throw resumeOptionsErrorOf(`${entry.name} has no run folder in ${runsFolder}, so there is no ended run to resume.`,);
}

/**
 The finished run whose session this resume keeps.
 */
const finishedRun = `${entry.name}-${String(newestRun,)}`;

if (!await wroteItsSummary({ run: finishedRun, },)) {
  throw resumeOptionsErrorOf(`${finishedRun} holds no ${SUMMARY_FILE_NAME}, so it has not ended and is not resumed: a round that still runs would get a second writer.`,);
}

/**
 What the manager says the round's unit is doing.
 */
const standing = await roundStandingNow({
  run: runCommandWithChildProcess,
  unitName: `pi-${entry.name}.service`,
},);

if (standing === 'running') {
  // A round that runs is resumed by nobody. The session's own helper read a manager that could not answer as "not running", which
  // is how a round gets two writers on one branch.
  throw resumeOptionsErrorOf(`${entry.name} runs now, so it is not resumed: a round gets one writer at a time.`,);
}

/**
 The note's body.
 */
const body = (await readOrdinaryFile(noteFile,)).trim();

if (body === '') {
  throw resumeOptionsErrorOf(`${noteFile} holds no note, so there is nothing to resume the round for.`,);
}

/**
 The resume prompt's file name, which the entry names.
 */
const promptFile = `${entry.name}-resume-${String(newestRun + 1,)}-${slug}-prompt.md`;

/**
 Where the prompt is written before its name is given to it.
 */
const dottedPrompt = join(
  runsFolder,
  `.${promptFile}`,
);

await writeFile(
  dottedPrompt,
  resumePromptOf({
    branch: entry.branch,
    body,
  },),
  'utf8',
);
await rename(
  dottedPrompt,
  join(
    runsFolder,
    promptFile,
  ),
);

/**
 The batch list's name, which the session starts as a unit.
 */
const batchName = resumeBatchNameOf({ slug, },);

/**
 The day this resume was written, which its batch list is named for when the caller names none.
 */
const writtenOn = new Date()
  .toISOString()
  .slice(
  0,
  10,
  );

/**
 The batch list's path, which the caller may name and which is named after the day it was written otherwise.
 */
const batchFile = optionIn({
  commandLine: words,
  option: BATCH_FILE_OPTION,
},) || join(
  runsFolder,
  batchListNameOf({
    day: writtenOn,
    batch: batchName,
  },),
);

/**
 The entry that resumes the round.
 */
const resumed = resumeEntryOf({
  entry,
  prompt: promptFile,
  finishedRun,
},);

/**
 Where the batch list is written before its name is given to it.
 */
const dottedBatch = join(
  runsFolder,
  `.${batchFile.slice(batchFile.lastIndexOf('/') + 1,)}`,
);

await writeFile(
  dottedBatch,
  `${JSON.stringify(
    [resumed,],
    undefined,
    2
  )}\n`,
  'utf8',
);
await rename(
  dottedBatch,
  batchFile,
);

process.stdout
  .write(`resumes: ${entry.name} | run ${String(newestRun + 1,)} | note of ${String(wordCountOf(body,),)} words | prompt ${promptFileOf({
      entry: resumed,
      runsFolder,
    },)}\n`,);
process.stdout
  .write(`BATCH ${batchName}\n`,);
