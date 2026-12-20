#!/usr/bin/env node
/**
 `report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer`: counts, for each Claude Code transcript it is given, how
 many answers it holds, the whole context those answers read, and the context its newest answer read; and with `--mark-tokens`
 waits, bounded, until one transcript's newest answer has read more than that mark. See `README.md` for the options.

 The mark is the caller's: the command holds no figure of its own, because the number is the owner's answer to the session and the
 unit that runs this command carries it. Nothing of a message's text is read out, kept or printed: a transcript holds every word a
 subagent read and wrote.

 @module
 */

import {
  argv,
  stderr,
  stdout,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import { TranscriptUnreadableError, } from './a-claude-transcript-read-as-the-answers-it-holds.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { optionIn, } from './option-in.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import { requiredPositiveNumber, } from './required-option-values.ts';
import {
  type ContextReadWithAnAnswer,
  contextReadIn,
} from './the-context-a-claude-subagent-reads-with-an-answer.ts';
import {
  nonePassedTheMarkLineOf,
  pastTheMarkLineOf,
  transcriptLineOf,
} from './the-lines-a-transcript-reading-prints.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import {
  type MarkWaitEnding,
  waitForATranscriptToPassItsMark,
} from './waiting-for-a-transcript-to-pass-a-mark.ts';

/**
 The command's own name, which its usage line begins with.
 */
const COMMAND = 'report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer';

/**
 The command's command line, for the error message.
 */
const USAGE = `${COMMAND} [--mark-tokens=<n> [--bound-seconds=<n>] [--period-seconds=<n>]] <transcript> [<transcript>]...`;

/**
 The option that names the mark a wait ends on.
 */
const MARK_OPTION = '--mark-tokens=';

/**
 The option that names how long a wait may take.
 */
const BOUND_OPTION = '--bound-seconds=';

/**
 The option that names how long to wait between two reads of the transcripts.
 */
const PERIOD_OPTION = '--period-seconds=';

/**
 Seconds between two reads of the transcripts when the caller names none: the session's own pause, kept as it was, because an
 owner's answer lands within minutes and a read costs a whole transcript's lines.
 */
const DEFAULT_PERIOD_SECONDS = 120;

/**
 What a word of the command line that is no transcript begins with, so a transcript is told from an option.
 */
const OPTION_PREFIX = '--';

/**
 The status of a report printed, and of a wait whose transcript passed the mark.
 */
const STATUS_OF_AN_ANSWER = 0;

/**
 The status of a wait that ended at its bound with no transcript's newest answer past the mark.
 */
const STATUS_NONE_BEFORE_THE_BOUND = 1;

/**
 The status of a command a transcript stopped, whose counts are not reported at all: a count of zero answers would read as an
 agent that has answered nothing.
 */
const STATUS_A_TRANSCRIPT_COULD_NOT_BE_READ = 2;

/**
 A command line this command cannot use.
 */
class ContextReadingOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ContextReadingOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw contextReadingOptionsErrorOf('no transcript is named',);
 ```
 */
function contextReadingOptionsErrorOf(message: string,): Error {
  return new ContextReadingOptionsError(message,);
}

/**
 Reads a number of seconds, or the figure the command ships when the caller names none.

 @param given - the option's text, empty when the line carries the option not

 @param name - the option's name, without the leading dashes

 @returns the seconds to wait, shipped or given

 @throws ContextReadingOptionsError when the option is not a number above zero

 @example
 ```ts
 const periodSeconds = secondsOf({ given: '', name: 'period-seconds', },);
 ```
 */
function secondsOf({
  given,
  name,
}: {
  readonly given: string;
  readonly name: string;
},): number {
  return (given === '')
    ? DEFAULT_PERIOD_SECONDS
    : requiredPositiveNumber({
      value: given,
      name,
      usage: USAGE,
      errorOf: contextReadingOptionsErrorOf,
    },);
}

/**
 Prints the one line a transcript that cannot be read stops the command with, and ends the command there.

 @param message - the stop's own line, which the error of a transcript that could not be read carries

 @example
 ```ts
 stopOn({ message: error.message },);
 ```
 */
function stopOn({ message, }: { readonly message: string },): never {
  stderr.write(`${message}\n`,);
  process.exit(STATUS_A_TRANSCRIPT_COULD_NOT_BE_READ,);
}

/**
 Reads one transcript, for a wait that hands its reading a path where the reader takes a named request.

 @param file - the transcript

 @returns what the transcript came to

 @throws TranscriptUnreadableError when the transcript cannot be read, naming the file and the operating system's reason

 @example
 ```ts
 const read = await readingOfFile('/sessions/a-merge-owner.jsonl',);
 ```
 */
async function readingOfFile(file: string,): Promise<ContextReadWithAnAnswer> {
  return await contextReadIn({ file, },);
}

/**
 Passes a wait's time, so the wait reads the clock of this command and no other.

 @param milliseconds - how long to wait

 @example
 ```ts
 await sleep(1_000,);
 ```
 */
async function sleep(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
}

/**
 Reads every transcript the caller named, before any of them is printed, so a stop leaves no report line beside it.

 @param files - the transcripts, in the order the caller wrote them

 @returns one line per transcript, or the stop of the transcript that could not be read

 @example
 ```ts
 const read = await linesOfEveryTranscript({ files },);
 ```
 */
async function linesOfEveryTranscript({ files, }: { readonly files: readonly string[] },): Promise<
  | { readonly lines: readonly string[] }
    | { readonly error: TranscriptUnreadableError }
  > {
  /**
   The lines of the transcripts read so far.
   */
  const lines: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one transcript after another, each read before the next, so a stop names the file it
     belongs to and the lines keep the order the caller wrote them in. See doc/lint/sequential-awaits.md. */
  for (const file of files) {
    try {
      lines.push(transcriptLineOf({ read: await contextReadIn({ file, },), },),);
    }
    catch (error) {
      if (!(error instanceof TranscriptUnreadableError)) {
        throw error;
      }
      return { error, };
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return { lines, };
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
    'mark-tokens': { type: 'string', },
    'bound-seconds': { type: 'string', },
    'period-seconds': { type: 'string', },
  },
  usage: USAGE,
  errorOf: contextReadingOptionsErrorOf,
  allowPositionals: true,
},);

/**
 The transcripts the caller named, in the order it named them.
 */
const files = words.filter(function isNoOption(word,) {
  return !word.startsWith(OPTION_PREFIX,);
},);

if (files.length === 0) {
  throw new ContextReadingOptionsError(`no transcript is named, so there is nothing to read.\nUsage: ${USAGE}`,);
}

/**
 The mark the caller named, or empty text when it named none, which asks for the report rather than a wait.
 */
const markGiven = optionIn({
  commandLine: words,
  option: MARK_OPTION,
},);

if (markGiven === '') {
  if ((optionIn({
    commandLine: words,
    option: BOUND_OPTION,
  },) !== '') || (optionIn({
    commandLine: words,
    option: PERIOD_OPTION,
  },) !== '')) {
    throw new ContextReadingOptionsError(
      `--mark-tokens is what the wait is for, and a bound or a period without it names no wait at all.\nUsage: ${USAGE}`,
    );
  }
  /**
   Every transcript's line, or the stop of the one that could not be read.
   */
  const read = await linesOfEveryTranscript({ files, },);
  if ('error' in read) {
    stopOn({ message: read.error
      .message, },);
  }
  stdout.write(`${read.lines
    .join('\n',)}\n`,);
  process.exit(STATUS_OF_AN_ANSWER,);
}

/**
 The mark a transcript's newest answer must pass.
 */
const markTokens = requiredPositiveNumber({
  value: markGiven,
  name: 'mark-tokens',
  usage: USAGE,
  errorOf: contextReadingOptionsErrorOf,
},);

/**
 How long the wait may take.
 */
const boundSeconds = requiredPositiveNumber({
  value: optionIn({
    commandLine: words,
    option: BOUND_OPTION,
  },),
  name: 'bound-seconds',
  usage: USAGE,
  errorOf: contextReadingOptionsErrorOf,
},);

/**
 How long to wait between two reads of the transcripts.
 */
const periodSeconds = secondsOf({
  given: optionIn({
    commandLine: words,
    option: PERIOD_OPTION,
  },),
  name: 'period-seconds',
},);

try {
  /**
   What the wait ended with.
   */
  const ending: MarkWaitEnding = await waitForATranscriptToPassItsMark({
    files,
    markTokens,
    deadline: Date.now() + (boundSeconds * MILLISECONDS_PER_SECOND),
    periodMilliseconds: periodSeconds * MILLISECONDS_PER_SECOND,
    readingOf: readingOfFile,
    now: Date.now,
    wait: sleep,
  },);
  stdout.write(`${((ending.kind === 'past the mark')
    ? pastTheMarkLineOf({
      read: ending.read,
      markTokens,
    },)
    : nonePassedTheMarkLineOf({
      markTokens,
      boundSeconds,
    },))}\n`,);
  process.exitCode = (ending.kind === 'past the mark') ? STATUS_OF_AN_ANSWER : STATUS_NONE_BEFORE_THE_BOUND;
}
catch (error) {
  if (!(error instanceof TranscriptUnreadableError)) {
    throw error;
  }
  stopOn({ message: error.message, },);
}
