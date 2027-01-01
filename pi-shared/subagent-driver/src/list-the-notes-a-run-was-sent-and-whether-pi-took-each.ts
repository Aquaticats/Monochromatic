#!/usr/bin/env node
/**
 `list-the-notes-a-run-was-sent-and-whether-pi-took-each`: prints one line for every steering note the driver looked at in a run
 folder's feed, and one line for every note still standing in the run's inbox that the feed has no line for yet. See `README.md` for
 the options.

 A note Pi kept aside is a note the round never acted on, and a note still waiting is one the driver has not looked at: a session
 that steered a round reads this rather than assuming the round took the correction. Nothing here starts, ends or steers a run.

 @module
 */

import {
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { argv, } from 'node:process';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  RUN_FEED_FILE_NAME,
  RUN_INBOX_FOLDER_NAME,
} from './names-in-a-run-folder.ts';
import {
  notesInFeed,
  sentNoteLineOf,
  waitingNoteLineOf,
  waitingNotesOf,
} from './notes-a-run-was-sent.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  requiredText,
  type RequiredOption,
} from './required-option-values.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's command line, for the error message.
 */
const USAGE = 'list-the-notes-a-run-was-sent-and-whether-pi-took-each --run-folder=<folder> [--run-folder=<folder>]...';

/**
 The option that names one run folder.
 */
const RUN_FOLDER_OPTION = '--run-folder=';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 A command line the command cannot use.
 */
class NoteListingOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'NoteListingOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw noteListingOptionsErrorOf('--run-folder is required.',);
 ```
 */
function noteListingOptionsErrorOf(message: string,): Error {
  return new NoteListingOptionsError(message,);
}

/**
 Reads the run folders the command was given.

 @param words - arguments, as the process was given them

 @returns every run folder named, in the order it was written

 @example
 ```ts
 const folders = runFoldersIn(['--run-folder=/runs/a-1',],);
 ```
 */
function runFoldersIn(words: readonly string[],): readonly string[] {
  return words.filter(function namesARunFolder(word,) {
    return word.startsWith(RUN_FOLDER_OPTION,);
  },)
    .map(function folderOf(word,) {
      /**
       The option this word carries, which is the one its value is read from.
       */
      const option: RequiredOption = {
        value: word.slice(RUN_FOLDER_OPTION.length,),
        name: 'run-folder',
        usage: USAGE,
        errorOf: noteListingOptionsErrorOf,
      };
      return requiredText(option,);
    },);
}

/**
 Reads a run folder's feed, which is empty text for a run that wrote none.

 @param runFolder - run folder the driver made

 @returns the feed's text

 @throws the error the read gave, other than a feed that is not there

 @example
 ```ts
 const feed = await feedTextOf('/runs/a-round-1');
 ```
 */
async function feedTextOf(runFolder: string,): Promise<string> {
  try {
    return await readOrdinaryFile(join(
      runFolder,
      RUN_FEED_FILE_NAME,
    ),);
  }
  catch (error) {
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
    return '';
  }
}

/**
 Reads a run folder's inbox, which holds nothing for a run whose inbox is not there.

 @param runFolder - run folder the driver made

 @returns every entry of the inbox

 @throws the error the read gave, other than an inbox that is not there

 @example
 ```ts
 const entries = await inboxEntriesOf('/runs/a-round-1');
 ```
 */
async function inboxEntriesOf(runFolder: string,): Promise<readonly string[]> {
  try {
    return await readdir(join(
      runFolder,
      RUN_INBOX_FOLDER_NAME,
    ),);
  }
  catch (error) {
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
    return [];
  }
}

/**
 Reads the lines one run folder's notes print.

 @param runFolder - run folder the driver made

 @returns the lines of the notes the feed records, then the lines of the notes still waiting

 @example
 ```ts
 const lines = await noteLinesOf('/runs/a-round-1');
 ```
 */
async function noteLinesOf(runFolder: string,): Promise<readonly string[]> {
  /**
   The notes the feed records.
   */
  const sent = notesInFeed({ shown: await feedTextOf(runFolder,), },);
  /**
   The entries still standing in the inbox, of which the driver has looked at the ones the feed names.
   */
  const waiting = waitingNotesOf({
    entries: await inboxEntriesOf(runFolder,),
    sent,
  },);
  return [
    ...sent.map(function lineOf(note,) {
      return sentNoteLineOf(note,);
    },),
    ...waiting.map(function lineOf(file,) {
      return waitingNoteLineOf(file,);
    },),
  ];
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

parseCommandLine({
  commandLine: argv.slice(2,),
  options: {
    'run-folder': {
      type: 'string',
      multiple: true,
    },
  },
  usage: USAGE,
  errorOf: noteListingOptionsErrorOf,
},);

/**
 The run folders named, in the order they were written.
 */
const runFolders = runFoldersIn(argv.slice(2,),);
if (runFolders.length === 0) {
  throw new NoteListingOptionsError(
    `--run-folder is required at least once, because every note stands in a run's own inbox.\nUsage: ${USAGE}`,
  );
}

/**
 The lines to print, each headed by the run it belongs to.
 */
const lines = await Promise.all(runFolders.map(async function runLines(runFolder,) {
  return [
    `=== ${runFolder}`,
    ...await noteLinesOf(runFolder,),
  ];
},));

process.stdout
  .write(`${lines.flat()
    .join('\n',)}\n`,);
