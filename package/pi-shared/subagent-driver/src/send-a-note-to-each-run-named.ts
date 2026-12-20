#!/usr/bin/env node
/**
 `send-a-note-to-each-run-named`: publishes one note into the inbox of every run named, under one name, and says for each run
 whether the note is published. See `README.md` for the options.

 A session steers a night's rounds with one note, and the note reaches a run only once it is whole and only once the driver is up:
 the entry is written under a dot name and renamed, and a run folder without a `feed.jsonl` is refused rather than left holding an
 entry the driver refuses the folder for. One run that refuses the note does not stop the others, and the command exits non-zero
 when any refused it.

 @module
 */

import { argv, } from 'node:process';
import {
  NoteNotPublishedError,
  publishNote,
} from './a-note-put-in-a-runs-inbox.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import { requiredText, } from './required-option-values.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's command line, for the error message.
 */
const USAGE = 'send-a-note-to-each-run-named --name=<the note\'s name> --text=<a file holding the note> '
  + '--run-folder=<folder> [--run-folder=<folder>]...';

/**
 The option that names one run folder.
 */
const RUN_FOLDER_OPTION = '--run-folder=';

/**
 The option that names the note in the inbox.
 */
const NAME_OPTION = '--name=';

/**
 The option that names the file holding the note.
 */
const TEXT_OPTION = '--text=';

/**
 A command line the command cannot use.
 */
class NoteOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'NoteOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw noteOptionsErrorOf('--name is required.',);
 ```
 */
function noteOptionsErrorOf(message: string,): Error {
  return new NoteOptionsError(message,);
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
        errorOf: noteOptionsErrorOf,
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
    name: { type: 'string', },
    text: { type: 'string', },
    'run-folder': {
      type: 'string',
      multiple: true,
    },
  },
  usage: USAGE,
  errorOf: noteOptionsErrorOf,
},);

/**
 The run folders named, in the order they were written.
 */
const runFolders = valuesOf({
  commandLine: words,
  option: RUN_FOLDER_OPTION,
  name: 'run-folder',
},);
if (runFolders.length === 0) {
  throw new NoteOptionsError(`--run-folder is required at least once, because a note goes into a run's own inbox.\nUsage: ${USAGE}`);
}

/**
 The name the note takes in every inbox, which is one entry and not a path.
 */
const name = requiredText({
  value: valuesOf({
    commandLine: words,
    option: NAME_OPTION,
    name: 'name',
  },)
    .at(-1,),
  name: 'name',
  usage: USAGE,
  errorOf: noteOptionsErrorOf,
},);

/**
 The file holding the note.
 */
const textFile = requiredText({
  value: valuesOf({
    commandLine: words,
    option: TEXT_OPTION,
    name: 'text',
  },)
    .at(-1,),
  name: 'text',
  usage: USAGE,
  errorOf: noteOptionsErrorOf,
},);

/**
 The note itself, kept exactly as the file holds it: a note is a prompt, and its own words are the instruction.
 */
const text = await readOrdinaryFile(textFile,);

/**
 The run folders that refused the note, each with the line its refusal printed.
 */
const refused: string[] = [];

// One run after another, so the lines print in the order the runs were named and each names its own run.
/* oxlint-disable eslint/no-await-in-loop -- see the reason above; doc/lint/sequential-awaits.md. */
for (const runFolder of runFolders) {
  try {
    process.stdout
      .write(`${await publishNote({
      runFolder,
      name,
      text,
    },)}\n`,);
  }
  catch (error) {
    if (!(error instanceof NoteNotPublishedError)) {
      throw error;
    }
    refused.push(`${runFolder}: the note is not published: ${error.message}`);
  }
}
/* oxlint-enable eslint/no-await-in-loop */

if (refused.length > 0) {
  process.stderr
    .write(`${refused.join('\n',)}\n`,);
  process.exitCode = 1;
}
