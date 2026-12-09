/**
 The words that load this package's extension at a shell command's standard error, and what the file it writes is named.

 The entry sits beside the driver's own, as the guard's and the masking's do, so a checkout loads the source and an installed copy loads
 the built file without either name being written twice.

 @module
 */

import { siblingCommandEntry, } from './sibling-command-entry.ts';

//region Constants

/**
 The entry of this package that Pi loads as the extension at a shell command's standard error.
 */
export const A_COMMANDS_STANDARD_ERROR_GOES_TO_A_FILE_ENTRY_NAME = 'a-commands-standard-error-goes-to-a-file-extension';

//endregion Constants

//region Pi's command line

/**
 Builds the words that load that extension in the Pi of one run.

 @param folder - the folder the driver's own entry is in, which the extension's entry sits beside

 @returns the words Pi is started with

 @example
 ```ts
 const words = await aCommandsStandardErrorGoesToAFileArguments({ folder: import.meta.dirname, });
 ```
 */
export async function aCommandsStandardErrorGoesToAFileArguments({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
  return [
    '--extension',
    await siblingCommandEntry({
      folder,
      command: A_COMMANDS_STANDARD_ERROR_GOES_TO_A_FILE_ENTRY_NAME,
    },),
  ];
}

//endregion Pi's command line
