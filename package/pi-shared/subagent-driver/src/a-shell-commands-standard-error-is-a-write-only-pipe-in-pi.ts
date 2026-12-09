/**
 The words that load this package's extension at a shell command's standard error: the entry Pi loads with `--extension`, and the
 function that builds the words for one run.

 The entry sits beside the driver's own, as the guard's and the masking's do, so a checkout runs the source and an installed copy runs
 the built file without either name being written twice.

 @module
 */

import { siblingCommandEntry, } from './sibling-command-entry.ts';

//region Constants

/**
 The entry of this package that Pi loads as the extension at a shell command's standard error.
 */
export const PIPE_AT_A_COMMANDS_STANDARD_ERROR_ENTRY_NAME = 'a-shell-commands-standard-error-is-a-write-only-pipe-extension';

//endregion Constants

//region Pi's command line

/**
 Builds the words that load that extension in the Pi of one run.

 @param folder - the folder the driver's own entry is in, which the extension's entry sits beside

 @returns the words Pi is started with

 @example
 ```ts
 const words = await pipeAtACommandsStandardErrorArguments({ folder: import.meta.dirname, });
 ```
 */
export async function pipeAtACommandsStandardErrorArguments({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
  return [
    '--extension',
    await siblingCommandEntry({
      folder,
      command: PIPE_AT_A_COMMANDS_STANDARD_ERROR_ENTRY_NAME,
    },),
  ];
}

//endregion Pi's command line
