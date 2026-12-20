/**
 Reads the worktree launcher's options, carrying an old `--cpu` over to `--cpu-percent` only for a run whose own record shows
 this is a wake or resume, and answering a refused command line as its own sentence rather than as a stack through the built file.

 @module
 */

import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { carriedOverOldCpuOptionIn, } from './old-cpu-option-of-a-resumed-run.ts';
import {
  WorktreeLauncherOptionsError,
  parseWorktreeLauncherOptions,
} from './parse-worktree-launcher-options.ts';

/**
 What reading one launch's words came to: the options and the words to carry through a wake, or the sentence refusing them.
 */
export type LauncherOptionsRead =
  | {
    readonly commandLine: readonly string[];
    readonly options: ReturnType<typeof parseWorktreeLauncherOptions>;
  }
    | {
      readonly refusal: string;
    };

/**
 Reads one launch's words and options.

 @param words - the launcher's arguments after its program name

 @param checkoutFolder - the checkout the run's worktree will be made in

 @returns the words to carry through a wake and what the run was asked for, or the refusal sentence

 @example
 ```ts
 const read = await worktreeLauncherOptionsIn({ words: ['--name=a',], checkoutFolder: '/repo', });
 ```
 */
export async function worktreeLauncherOptionsIn({
  words,
  checkoutFolder,
}: {
  readonly words: readonly string[];
  readonly checkoutFolder: string;
}): Promise<LauncherOptionsRead> {
  try {
    /**
     The launcher's words, with an old `--cpu` carried over to `--cpu-percent` only when the run's own record shows this is a
     wake or resume of that run.
     */
    const commandLine = await carriedOverOldCpuOptionIn({ commandLine: words, },);
    return {
      commandLine,
      options: parseWorktreeLauncherOptions({
        commandLine,
        checkoutFolder,
      },),
    };
  }
  catch (error) {
    if (error instanceof WorktreeLauncherOptionsError) {
      return { refusal: error.message, };
    }
    throw error;
  }
}

/**
 Reads one launch's words and options, resolving the checkout folder from the command's own when the caller names none, after
 the options were refused or accepted so an unknown option is named before any checkout lookup.

 @param words - the launcher's arguments after its program name

 @returns the words to carry through a wake and what the run was asked for, or the refusal sentence

 @example
 ```ts
 const read = await worktreeLauncherOptionsInTheCheckout({ words: ['--name=a',], });
 ```
 */
export async function worktreeLauncherOptionsInTheCheckout({
  words,
}: {
  readonly words: readonly string[];
}): Promise<LauncherOptionsRead> {
  /**
   What the words and the resolved checkout folder answered.
   */
  const read = await worktreeLauncherOptionsIn({
    words,
    checkoutFolder: '',
  },);
  if ('refusal' in read) {
    return read;
  }
  /**
   The launcher's words and the options the parser read before the checkout folder was resolved.
   */
  const {
    commandLine,
    options: parsedOptions,
  } = read;
  /**
   The checkout the caller named, or empty text when it named none.
   */
  const namedCheckoutFolder = parsedOptions.checkoutFolder;
  /**
   The checkout the run's worktree is made in.
   */
  const checkoutFolder = (namedCheckoutFolder === '')
    ? await checkoutFolderOf({ from: process.cwd(), },)
    : namedCheckoutFolder;
  return {
    commandLine,
    options: {
      ...parsedOptions,
      checkoutFolder,
    },
  };
}
