#!/usr/bin/env node
/**
 `write-the-prompts-and-batches-of-a-file-of-briefs`: reads one file of briefs, writes each brief's prompt and the batch list of one
 entry that starts it, holds each brief that waits on nothing in the queue of held batches at the next order, and prints one line per
 brief and, last, the next free order. See `README.md` for the options.

 The whole file is checked before anything is written, so a file whose fourth brief is wrong writes no prompt for its first: a brief
 the command cannot check is refused in one line, and nothing is written for it.

 It starts nothing and merges nothing. A brief that waits for another round is written and not held, and its line names the rounds it
 waits for, because a hold is what releases it and the session runs that hold once the rounds it names have merged.

 The frames are the package's own, and the frame a `driver-host` brief takes is the caller's: a read-only round and a round that
 changes a package are both on this workstation, so a default would hand a read-only round a frame that lets it write.

 @module
 */

import {
  mkdir,
  rename,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import {
  argv,
  env,
} from 'node:process';
import { planOfABriefsFile, } from './a-briefs-file-becomes-prompts-and-batches.ts';
import { briefsOfAFile, } from './checks-of-a-file-of-briefs.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import {
  ROUND_FRAME_NAMES,
  isRoundFrameName,
} from './frames-of-a-round.ts';
import { holdBatch, } from './held-batches.ts';
import { optionIn, } from './option-in.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  requiredPositiveNumber,
  requiredText,
} from './required-option-values.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { problemsOfTwoBriefsOnOneFile, } from './two-briefs-that-name-one-file.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

/**
 The command's own name, which the help names.
 */
const COMMAND = 'write-the-prompts-and-batches-of-a-file-of-briefs';

/**
 The command's command line, for the error message.
 */
const USAGE =
  `${COMMAND} --briefs=<file> --first-order=<n> --waiting-folder=<folder> [--frame-for-a-driver-host-round=<${ROUND_FRAME_NAMES.join('|')}>] [--already-handled=<name>]... [--runs-folder=<folder>] [--provider=<name>] [--model=<name>]`;

/**
 The option that names the file of briefs.
 */
const BRIEFS_OPTION = '--briefs=';

/**
 The option that names the order the first brief that waits on nothing is held at.
 */
const FIRST_ORDER_OPTION = '--first-order=';

/**
 The option that names the frame a `driver-host` brief's prompt is written from.
 */
const FRAME_OPTION = '--frame-for-a-driver-host-round=';

/**
 The option that names one round whose brief the session has already written and held, which may be given more than once.
 */
const ALREADY_HANDLED_OPTION = '--already-handled=';

/**
 The option that names the folder the prompts and the batch lists are written in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the queue of held batches.
 */
const WAITING_FOLDER_OPTION = '--waiting-folder=';

/**
 The option that names the provider the batch entries ask for.
 */
const PROVIDER_OPTION = '--provider=';

/**
 The option that names the model the batch entries ask for.
 */
const MODEL_OPTION = '--model=';

/**
 A command line this command cannot use.
 */
class BriefsFileOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'BriefsFileOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw briefsFileOptionsErrorOf('--briefs is required.',);
 ```
 */
function briefsFileOptionsErrorOf(message: string,): Error {
  return new BriefsFileOptionsError(message,);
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

/**
 The file of briefs.
 */
const briefsFile = requiredText({
  value: optionIn({
    commandLine: words,
    option: BRIEFS_OPTION,
  },),
  name: 'briefs',
  usage: USAGE,
  errorOf: briefsFileOptionsErrorOf,
},);

/**
 The order the first brief that waits on nothing is held at.
 */
const firstOrder = requiredPositiveNumber({
  value: optionIn({
    commandLine: words,
    option: FIRST_ORDER_OPTION,
  },),
  name: 'first-order',
  usage: USAGE,
  errorOf: briefsFileOptionsErrorOf,
},);

if (!Number.isInteger(firstOrder,)) {
  throw briefsFileOptionsErrorOf(`--first-order must be a whole number above zero; it was "${String(firstOrder,)}".\nUsage: ${USAGE}`);
}

/**
 The queue of held batches.
 */
const waitingFolder = requiredText({
  value: optionIn({
    commandLine: words,
    option: WAITING_FOLDER_OPTION,
  },),
  name: 'waiting-folder',
  usage: USAGE,
  errorOf: briefsFileOptionsErrorOf,
},);

/**
 The folder the prompts and the batch lists are written in.
 */
const runsFolder = optionIn({
  commandLine: words,
  option: RUNS_FOLDER_OPTION,
},) || join(
  homedir(),
  ...DEFAULT_RUNS_FOLDER_IN_HOME,
);

/**
 The frame the caller named for the file's `driver-host` briefs, or empty text when it named none.
 */
const frameGiven = optionIn({
  commandLine: words,
  option: FRAME_OPTION,
},);

/**
 The rounds whose briefs the session has already written and held.
 */
const alreadyHandled = words
  .filter(function namesAnAlreadyHandledRound(word,) {
    return word.startsWith(ALREADY_HANDLED_OPTION,);
  },)
  .map(function nameOf(word,) {
    return word.slice(ALREADY_HANDLED_OPTION.length,);
  },);

/**
 What the file of briefs answered: the briefs it holds and one line per brief it refuses.
 */
const read = briefsOfAFile({
  shown: await readOrdinaryFile(briefsFile,),
  file: briefsFile,
},);

/**
 The lines the whole file fails by, which keep every brief of it unwritten.
 */
const problems = [
  ...read.problems,
  // A brief is checked against its neighbours only once every brief of the file could be read: a brief left out would silence the
  // check that keeps two rounds off one file.
  ...((read.problems
    .length
    === 0)
    ? problemsOfTwoBriefsOnOneFile({
      briefs: read.briefs,
      file: briefsFile,
    },)
    : []),
  ...((frameGiven === '') ? [] : (isRoundFrameName(frameGiven,)
    ? []
    : [`--frame-for-a-driver-host-round names no frame this package has: it reads ${ROUND_FRAME_NAMES.join(', ',)}, and it was given "${frameGiven}".`])),
  // The frame a `driver-host` brief takes is the caller's, and a file with one such brief and no frame named is a file whose
  // prompts cannot be written: a default would hand a read-only round a frame that lets it write.
  ...(((frameGiven === '')
    && read.briefs
      .some(function isADriverHostBrief(brief,) {
        return brief.kind === 'driver-host';
      },))
    ? [`--frame-for-a-driver-host-round is required: this file holds a driver-host brief, and a read-only round and a round that changes a package are both on this workstation, so the brief's kind does not say which frame its prompt takes.`]
    : []),
];

if (problems.length > 0) {
  for (const problem of problems) {
    process.stderr
      .write(`${problem}\n`,);
  }
  process.exitCode = 1;
  process.exit(1,);
}

/**
 The checkout the command was run in, which each prompt's worktree path is read from, and the day the batch lists are named for.
 */
const checkoutFolder = await checkoutFolderOf({ from: process.cwd(), },);

/**
 What every brief of the file becomes.
 */
const plan = planOfABriefsFile({
  briefs: read.briefs,
  firstOrder,
  ...(isRoundFrameName(frameGiven,) ? { frameForADriverHost: frameGiven, } : {}),
  alreadyHandled,
  runsFolder,
  day: new Date()
    .toISOString()
    .slice(
    0,
    10,
    ),
  provider: optionIn({
    commandLine: words,
    option: PROVIDER_OPTION,
  },),
  model: optionIn({
    commandLine: words,
    option: MODEL_OPTION,
  },),
  checkoutFolder,
  home: env.HOME ?? homedir(),
},);

/**
 Writes one file under a dotted name and renames it into place, so a launcher that lists the runs folder never reads half of it.

 @param path - the file's path once it is written

 @param content - what the file holds
 */
async function writeUnderADottedName({
  path,
  content,
}: {
  readonly path: string;
  readonly content: string;
}): Promise<void> {
  /**
   The dotted path the file is written under first.
   */
  const dotted = join(
    dirname(path,),
    `.${basename(path,)}`,
  );
  await writeFile(
    dotted,
    content,
    'utf8',
  );
  await rename(
    dotted,
    path,
  );
}

// A computer that has started no run yet has no runs folder.
await mkdir(
  runsFolder,
  { recursive: true, },
);

/* oxlint-disable eslint/no-await-in-loop -- one brief after another, because a brief's batch list must be written before it is
   held. See doc/lint/sequential-awaits.md. */
for (const planned of plan.briefs) {
  if (!planned.handled) {
    await writeUnderADottedName({
      path: planned.promptFile,
      content: planned.prompt,
    },);
    await writeUnderADottedName({
      path: planned.batchFile,
      content: `${JSON.stringify(
        [planned.entry,],
        undefined,
        2
      )}\n`,
    },);
    if (planned.order === undefined) {
      // A brief that waits is written and not held: nothing starts it until the rounds it names have merged, and the hold that
      // releases it is the session's own command.
      process.stdout
        .write(`${planned.line}\n`,);
      continue;
    }
    await holdBatch({
      folder: waitingFolder,
      order: String(planned.order,),
      batch: planned.name,
    },);
  }
  process.stdout
    .write(`${planned.line}\n`,);
}
/* oxlint-enable eslint/no-await-in-loop */

process.stdout
  .write(`the next free order is ${String(plan.nextFreeOrder,)}\n`,);
