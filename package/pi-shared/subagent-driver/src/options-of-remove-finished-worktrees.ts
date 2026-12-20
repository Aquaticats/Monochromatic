/**
 What `remove-finished-worktrees` was asked for: its options, the defaults each one falls back to, and the way each is read.

 @module
 */

import { join, } from 'node:path';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { optionIn, } from './option-in.ts';
import {
  parseCommandLine,
  pathInsideFolder,
} from './parse-command-line-options.ts';

/**
 The command's command line, for the error message.
 */
export const REMOVE_FINISHED_WORKTREES_USAGE: string =
  'remove-finished-worktrees [--checkout-folder=<folder>] [--runs-folder=<folder>] [--review-folder=<folder>] '
    + '[--paused-file=<file>] [--process-folder=<folder>] [--apply] [--clean-folder=<path>] [--clean-word=<word>]...';

/**
 A command line `remove-finished-worktrees` cannot use.
 */
class RemoveFinishedWorktreesOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'RemoveFinishedWorktreesOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with
 */
function removeFinishedWorktreesOptionsErrorOf(message: string,): Error {
  return new RemoveFinishedWorktreesOptionsError(message,);
}

/**
 The option that names the checkout whose worktrees the launcher makes.
 */
const CHECKOUT_FOLDER_OPTION = '--checkout-folder=';

/**
 The option that names the folder the runs live in.
 */
const RUNS_FOLDER_OPTION = '--runs-folder=';

/**
 The option that names the folder that holds one folder per review.
 */
const REVIEW_FOLDER_OPTION = '--review-folder=';

/**
 The option that names a list of names that were paused, one per line after its first word.
 */
const PAUSED_FILE_OPTION = '--paused-file=';

/**
 The option that names the folder holding one entry per process.
 */
const PROCESS_FOLDER_OPTION = '--process-folder=';

/**
 The option that asks for the removals to be done rather than listed.
 */
const APPLY_OPTION = '--apply';

/**
 The option that names a folder inside the worktree to clean before it is removed.
 */
const CLEAN_FOLDER_OPTION = '--clean-folder=';

/**
 The option that names one word of the clean command.
 */
const CLEAN_WORD_OPTION = '--clean-word=';

/**
 The parts of the coordinator's runs folder below the home directory of whoever runs this.
 */
const DEFAULT_RUNS_FOLDER_IN_HOME: readonly string[] = [
  'temp',
  'agent',
  'pi-runs',
];

/**
 The parts of the coordinator's reviews folder below the home directory of whoever runs this.
 */
const DEFAULT_REVIEW_FOLDER_IN_HOME: readonly string[] = [
  'temp',
  'agent',
  'kimi-reviews',
];

/**
 What one run of `remove-finished-worktrees` was asked for.
 */
export type RemoveFinishedWorktreesOptions = {
  /**
   The checkout whose worktrees the launcher makes.
   */
  readonly checkoutFolder: string;

  /**
   The folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   The folder that holds one folder per review.
   */
  readonly reviewFolder: string;

  /**
   The file naming a list of names that were paused, empty when none was named.
   */
  readonly pausedFile: string;

  /**
   The folder holding one entry per process.
   */
  readonly processFolder: string;

  /**
   Whether the removals are done rather than listed.
   */
  readonly apply: boolean;

  /**
   A folder inside the worktree to clean before it is removed, empty when none was named.
   */
  readonly cleanFolder: string;

  /**
   The words of the clean command, empty when none was named.
   */
  readonly cleanWords: readonly string[];
};

/**
 Reads what one run of `remove-finished-worktrees` was asked for: the folders it reads and writes, the paused list, the process
 folder, whether it applies, and the clean command it names.

 @param words - the words the command was given

 @param startedIn - the folder the command was started in

 @param home - the home folder the default folders sit under

 @param environment - the environment the process folder is read from

 @returns what the command was asked for

 @example
 ```ts
 const options = await optionsOfRemoveFinishedWorktrees({ words: [], startedIn: '/repo/package/pi-shared/subagent-driver', home: '~', environment: {}, },);
 ```
 */
export async function optionsOfRemoveFinishedWorktrees({
  words,
  startedIn,
  home,
  environment,
}: {
  readonly words: readonly string[];
  readonly startedIn: string;
  readonly home: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<RemoveFinishedWorktreesOptions> {
  parseCommandLine({
    commandLine: words,
    options: {
      'checkout-folder': { type: 'string', },
      'runs-folder': { type: 'string', },
      'review-folder': { type: 'string', },
      'paused-file': { type: 'string', },
      'process-folder': { type: 'string', },
      apply: { type: 'boolean', },
      'clean-folder': { type: 'string', },
      'clean-word': {
        type: 'string',
        multiple: true,
      },
    },
    usage: REMOVE_FINISHED_WORKTREES_USAGE,
    errorOf: removeFinishedWorktreesOptionsErrorOf,
    pairs: [{
      first: 'clean-folder',
      second: 'clean-word',
      form: '--clean-folder=<path> --clean-word=<word>...',
    },],
  },);
  /**
   The folder inside the worktree to clean, as it was written.
   */
  const cleanFolderGiven = optionIn({
    commandLine: words,
    option: CLEAN_FOLDER_OPTION,
  },);
  if ((cleanFolderGiven !== '')
    && (pathInsideFolder({
      folder: '/worktree',
      path: cleanFolderGiven,
    },)
      .path
      === undefined)) {
    throw removeFinishedWorktreesOptionsErrorOf(
      `--clean-folder=${cleanFolderGiven} leaves the worktree, so nothing was removed; write --clean-folder=<path inside the worktree>.\nUsage: ${REMOVE_FINISHED_WORKTREES_USAGE}`,
    );
  }
  /**
   The option that names the checkout, as it was written.
   */
  const checkoutGiven = optionIn({
    commandLine: words,
    option: CHECKOUT_FOLDER_OPTION,
  },);

  /**
   The option that names the runs folder, as it was written.
   */
  const runsGiven = optionIn({
    commandLine: words,
    option: RUNS_FOLDER_OPTION,
  },);

  /**
   The option that names the reviews folder, as it was written.
   */
  const reviewGiven = optionIn({
    commandLine: words,
    option: REVIEW_FOLDER_OPTION,
  },);

  /**
   The option that names the process folder, as it was written.
   */
  const processGiven = optionIn({
    commandLine: words,
    option: PROCESS_FOLDER_OPTION,
  },);

  /**
   What this run of the command was asked for.
   */
  const options = {
    checkoutFolder: (checkoutGiven === '')
      // A task of this package runs in the package folder, so the folder the command was started in is not the checkout: the
      // checkout is the folder above it that holds `.git`, and a default of the package folder reads every unit as a run whose
      // worktree is gone, which is what this command reported on 2026-11-11.
      ? await checkoutFolderOf({ from: startedIn, },)
      : checkoutGiven,
    runsFolder: (runsGiven === '')
      ? join(
        home,
        ...DEFAULT_RUNS_FOLDER_IN_HOME,
      )
      : runsGiven,
    reviewFolder: (reviewGiven === '')
      ? join(
        home,
        ...DEFAULT_REVIEW_FOLDER_IN_HOME,
      )
      : reviewGiven,
    pausedFile: optionIn({
      commandLine: words,
      option: PAUSED_FILE_OPTION,
    },),
    processFolder: (processGiven === '') ? (environment.PI_RUNS_PROCESS_FOLDER ?? '/proc') : processGiven,
    apply: words.includes(APPLY_OPTION,),
    cleanFolder: optionIn({
      commandLine: words,
      option: CLEAN_FOLDER_OPTION,
    },),
    cleanWords: words.filter(function namesACleanWord(word,) {
      return word.startsWith(CLEAN_WORD_OPTION,);
    },)
      .map(function wordOf(word,) {
        return word.slice(CLEAN_WORD_OPTION.length,);
      },),
  };
  return options;
}
