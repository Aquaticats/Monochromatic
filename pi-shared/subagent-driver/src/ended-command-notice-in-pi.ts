/**
 What a run's Pi loads for the notice of a command the driver ends: the entry the driver names with `--extension`.

 @module
 */

import { siblingCommandEntry, } from './sibling-command-entry.ts';

//region Constants

/**
 The entry of this package that Pi loads as the notice's extension.
 */
export const ENDED_COMMAND_NOTICE_ENTRY_NAME = 'ended-command-notice-extension';

//endregion Constants

//region Pi's command line

/**
 Builds the words that load the notice's extension in the Pi of one run.

 @param folder - the folder the driver's own entry is in, which the extension's entry sits beside

 @returns the words Pi is started with

 @example
 ```ts
 const words = await endedCommandNoticeArguments({ folder: import.meta.dirname, });
 ```
 */
export async function endedCommandNoticeArguments({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
  return [
    '--extension',
    await siblingCommandEntry({
      folder,
      command: ENDED_COMMAND_NOTICE_ENTRY_NAME,
    },),
  ];
}

//endregion Pi's command line
