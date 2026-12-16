#!/usr/bin/env node
/**
 `count-standing-machines-names-across-every-remote-ref`: counts, for every machine a listing of rented machines names, the refs
 and the files of the checkout's remote that hold its name as a whole word. See `README.md` for the options.

 The rule it serves is the project's: the label of a machine that is alive goes into no committed file, no record and no issue, and
 a public branch is where that rule is tested, because a pushed branch is public at once
 (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`, "A destroyed machine's label may stay in
 evidence"). A count taken from scratch expires a day after it is written, so the count is a command of this package and this file
 is the one that takes it again.

 The listing is read from the program the caller names, through the package's own seam for running a program, so a test hands the
 command a stand-in and this file asks no provider anything by itself. It reads refs and never writes one: the only two reads it
 makes of git are `for-each-ref` and one `grep` per machine, and every ref reaches the grep as the object id the read of the refs
 answered for it, so a branch deleted while the machines are counted still reads.

 It names no machine, no address, no identifier, no project, no account, no key and no ref: a numeral, the two letters of a prefix
 and the words of a read that failed are all its lines carry. A listing that failed is no count at all, so the command says so and
 exits nonzero rather than counting nothing.

 @module
 */

import { argv, } from 'node:process';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import {
  lineCountOf,
  standingIn,
} from './machines-standing-by-prefix.ts';
import { optionIn, } from './option-in.ts';
import { requiredText, } from './required-option-values.ts';
import {
  type CommandOutput,
  runCommandWithChildProcess,
} from './run-command.ts';
import { complaintOf, } from './the-complaint-of-a-failed-command.ts';
import {
  failedListingLineOf,
  listingLineOf,
} from './the-lines-a-machines-standing-count-prints.ts';
import {
  machineCountFailedLineOf,
  machineCountLineOf,
  maskedObjectsIn,
  maskedRefsIn,
  noRemoteRefsLineOf,
  refsFailedLineOf,
  remoteRefsLineOf,
} from './the-lines-a-count-across-every-remote-ref-prints.ts';
import {
  type NamedMachine,
  GrepAnswerNotReadError,
  machinesNamedIn,
  refsAndFilesOf,
  remoteRefsIn,
} from './the-reads-of-a-count-across-every-remote-ref.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

//region Constants

/**
 The command's own name, which the help names.
 */
const COMMAND = 'count-standing-machines-names-across-every-remote-ref';

/**
 The command's command line, for the error message.
 */
const USAGE = `${COMMAND} --mvm=<program> --backend=<backend> [--checkout-folder=<folder>]`;

/**
 The option that names the program the listing is read from.
 */
const MVM_OPTION = '--mvm=';

/**
 The option that names the backend the listing is read from.
 */
const BACKEND_OPTION = '--backend=';

/**
 The option that names the checkout every git call is made in.
 */
const CHECKOUT_FOLDER_OPTION = '--checkout-folder=';

/**
 Every option this command reads, each with its equals sign.
 */
const READ_OPTIONS: readonly string[] = [
  MVM_OPTION,
  BACKEND_OPTION,
  CHECKOUT_FOLDER_OPTION,
];

/**
 How long the listing may take, in milliseconds.

 A listing asks the provider for the project's machines and then for the flavors of every region one of them stands in, so it is
 slower than the question `list-rented-machines-by-prefix-against-running-rounds` gives the same program: on 2026-12-06 the backend
 `ovh` answered it in about eleven seconds, measured at the real count of that day
 (`doc/the-count-across-every-remote-ref-of-2026-12-06.md`). Five minutes ends a listing that will not answer without cutting one
 that is merely slow under the load this machine carries.
 */
const LISTING_TIMEOUT_MILLISECONDS = 300_000;

/**
 How long one read of git may take, in milliseconds.

 One grep reads the tree of every remote ref, and what it costs grows with the tree and with the refs: on 2026-12-06 a probe over
 this checkout's 1,096 refs took seven minutes and twenty-one seconds in a scope of four processors, and the count's own grep over
 1,104 refs took about thirteen minutes and fifty seconds in a scope of two, while the read of the refs' names answered in under a
 second (`doc/the-count-across-every-remote-ref-of-2026-12-06.md`). The bound ends a read that will not answer; it is not a budget,
 so it is set far above what the work costs and one slow host does not cut a count.
 */
const GIT_READ_TIMEOUT_MILLISECONDS = 3_600_000;

//endregion Constants

/**
 A command line this command cannot use.
 */
export class RemoteRefsCountOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'RemoteRefsCountOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw remoteRefsCountOptionsErrorOf('--mvm is required.',);
 ```
 */
function remoteRefsCountOptionsErrorOf(message: string,): Error {
  return new RemoteRefsCountOptionsError(message,);
}

/**
 Reads what a command that did not answer said, in one line.

 A program that could not be started at all prints nothing on either stream and says why in the runner's own `problem`, so those
 words are read in place of the error stream: `listing exit -1` alone would tell a caller nothing about a misspelled `--mvm`.

 @param answered - what the command answered

 @returns the first and the last line it printed, cut to the bytes a line keeps, or the words of a program that never ran

 @example
 ```ts
 const complaint = complaintOfAnswer({ answered: listing });
 ```
 */
function complaintOfAnswer({ answered, }: { readonly answered: CommandOutput },): string {
  return complaintOf({ answered: {
    status: answered.status,
    stdout: answered.stdout,
    stderr: answered.problem ?? answered.stderr,
  }, },);
}

/**
 What counting one machine's name ended with: the refs and files that hold it, or the words the read failed with.
 */
type MachineCount =
  | {
    readonly refs: number;
    readonly files: number;
  }
    | { readonly problem: string };

/**
 Counts the refs and the files that hold one machine's name as a whole word, in one `git grep` over every remote ref.

 @param checkoutFolder - the checkout the git read is made in

 @param machine - the machine whose label is counted, which no line of this command prints

 @param objects - the object id of every ref of the checkout's remote, one for each ref, which the grep is given in place of a ref

 @returns the refs and files that hold the name, or the words the read failed with

 @example
 ```ts
 const counted = await countOfMachine({ checkoutFolder: '/repo', machine: { prefix: 'yg', name: 'yg-hopper' }, objects: ['1e2d3c'] });
 ```
 */
async function countOfMachine({
  checkoutFolder,
  machine,
  objects,
}: {
  readonly checkoutFolder: string;
  readonly machine: NamedMachine;
  readonly objects: readonly string[];
},): Promise<MachineCount> {
  /**
   What git answered when asked which files of every ref hold this name.
   */
  const grepped = await runCommandWithChildProcess({
    command: 'git',
    words: [
      'grep',
      '--name-only',
      '--null',
      '--word-regexp',
      '--fixed-strings',
      // git grep writes the option that names a pattern as -e and has no longer form of it.
      '-e',
      machine.name,
      ...objects,
    ],
    folder: checkoutFolder,
    timeoutMilliseconds: GIT_READ_TIMEOUT_MILLISECONDS,
  },);
  // git answers a name that stands nowhere with a status of 1 and nothing printed, which is the count of a name no ref holds.
  if (grepped.status === 1) {
    return {
      refs: 0,
      files: 0,
    };
  }
  if (grepped.status !== 0) {
    return { problem: complaintOfAnswer({ answered: grepped, },), };
  }
  try {
    return refsAndFilesOf({
      shown: grepped.stdout,
      objects,
    },);
  }
  catch (caught) {
    // A row this read cannot name is no count, and the words it answers with are its own, so no row of git's answer reaches a
    // line: the message names what is wrong and quotes nothing git printed.
    return {
      problem: (caught instanceof GrepAnswerNotReadError)
        ? caught.message
        : 'the answer git grep gave could not be read as the ref:path rows this count reads.',
    };
  }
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
 The words that begin with dashes and name no option this command reads.
 */
const foreignOptions = words.filter(function isForeign(word,) {
  return word.startsWith('--',) && (!READ_OPTIONS.some(function startsWithIt(option,) {
    return word.startsWith(option,);
  },));
},);
if (foreignOptions.length > 0) {
  throw new RemoteRefsCountOptionsError(
    `${COMMAND} reads --mvm, --backend and --checkout-folder and nothing else, and it was given ${
      foreignOptions.join(' ',)
    }.\nUsage: ${USAGE}`,
  );
}

/**
 The program the listing is read from, which the caller names so that no program of this file reaches a backend by itself.
 */
const mvm = requiredText({
  value: optionIn({
    commandLine: words,
    option: MVM_OPTION,
  },),
  name: 'mvm',
  usage: USAGE,
  errorOf: remoteRefsCountOptionsErrorOf,
},);

/**
 The backend the listing is read from.
 */
const backend = requiredText({
  value: optionIn({
    commandLine: words,
    option: BACKEND_OPTION,
  },),
  name: 'backend',
  usage: USAGE,
  errorOf: remoteRefsCountOptionsErrorOf,
},);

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
 The listing the program printed, asked of the backend the caller named.
 */
const listing = await runCommandWithChildProcess({
  command: mvm,
  words: [
    '--backend',
    backend,
    'list',
  ],
  timeoutMilliseconds: LISTING_TIMEOUT_MILLISECONDS,
},);

if (listing.status !== 0) {
  // A listing that ended nonzero is no count at all: counting nothing would tell a session that no committed ref holds a live
  // machine's name when the only place that machine appears is the listing nobody could read.
  process.stdout
    .write(`${failedListingLineOf({
      status: listing.status,
      complaint: complaintOfAnswer({ answered: listing, },),
    },)}\n`,);
  process.exitCode = 1;
}
else {
  /**
   The machines the listing holds, counted by their two-letter prefix.
   */
  const standing = standingIn({ shown: listing.stdout, },);
  process.stdout
    .write(`${listingLineOf({
      status: listing.status,
      standing,
      errorStreamLines: lineCountOf({ stream: listing.stderr, },),
    },)}\n`,);

  /**
   The machines the listing names, each with the label its name is counted by.
   */
  const machines: readonly NamedMachine[] = machinesNamedIn({ shown: listing.stdout, },);

  /**
   What `git for-each-ref` answered when asked for the checkout's remote refs.
   */
  const refs = await runCommandWithChildProcess({
    command: 'git',
    words: [
      'for-each-ref',
      '--format=%(refname)%09%(symref)%09%(objectname)',
      'refs/remotes',
    ],
    folder: checkoutFolder,
    timeoutMilliseconds: GIT_READ_TIMEOUT_MILLISECONDS,
  },);

  if (refs.status !== 0) {
    process.stdout
      .write(`${refsFailedLineOf({ complaint: complaintOfAnswer({ answered: refs, },), },)}\n`,);
    process.exitCode = 1;
  }
  else {
    /**
     The refs a machine's name is counted in, and how many refs pointed at another ref.
     */
    const remote = remoteRefsIn({ shown: refs.stdout, },);
    /**
     How many refs of the remote this count reads, which every machine's count is taken over.
     */
    const refsRead = remote.objects
      .length;
    // A checkout whose remote holds no ref is no place to count a name: a count over no ref is no count of a remote, and a `0`
    // here would answer "no branch holds it" from a checkout that was never fetched.
    if (refsRead === 0) {
      process.stdout
        .write(`${noRemoteRefsLineOf({ checkoutFolder, },)}\n`,);
      process.exitCode = 1;
    }
    else {
      process.stdout
        .write(`${remoteRefsLineOf({
          refs: refsRead,
          symbolic: remote.symbolic,
        },)}\n`,);

      // One machine after another, because git reads the tree of every ref for each name: asking for several names at once would
      // read every tree once for all of them instead of once each, and a reader gets each machine's line as soon as it is read.
      /* oxlint-disable eslint/no-await-in-loop -- see the reason above; doc/lint/sequential-awaits.md. */
      for (const machine of machines) {
        /**
         What counting this machine's name ended with.
         */
        const counted = await countOfMachine({
          checkoutFolder,
          machine,
          objects: remote.objects,
        },);
        if ('problem' in counted) {
          /**
           What the read failed with, with every ref and every object id this count passed masked out of it.
           */
          const complaint = maskedObjectsIn({
            shown: maskedRefsIn({
              shown: counted.problem,
              refs: remote.names,
            },),
            objects: remote.objects,
          },);
          process.stdout
            .write(`${machineCountFailedLineOf({
              prefix: machine.prefix,
              complaint,
            },)}\n`,);
          process.exitCode = 1;
          continue;
        }
        process.stdout
          .write(`${machineCountLineOf({
            prefix: machine.prefix,
            refs: counted.refs,
            files: counted.files,
          },)}\n`,);
      }
      /* oxlint-enable eslint/no-await-in-loop */
    }
  }
}
