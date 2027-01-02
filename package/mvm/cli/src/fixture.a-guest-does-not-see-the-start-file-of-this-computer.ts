/**
 What keeps a stand-in guest apart from the computer it runs on: a typed `exec`
 starts through a file `run-commit` writes on its machine, and a test that runs
 on such a machine would find the machine's file instead of its guest's.

 @module
 */

import { join, } from 'node:path';

/**
 Path of the start file, as `exec-shell.ts` names it; the test of `exec` in a run's machine holds the two equal.
 */
const START_FILE_OF_THIS_COMPUTER = '/usr/local/lib/mvm-start-where-the-run-works';

/**
 A guest's command line with the start file looked for in the guest's own folder.

 @param command - line the guest was asked to run

 @param folder - folder holding the guest

 @returns line that names no start file of this computer

 @example
 ```ts
 withTheGuestsOwnStartFile({ command: 'f=/usr/local/lib/mvm-start-where-the-run-works', folder: '/g' }); // 'f=/g/mvm-start-where-the-run-works'
 ```
 */
export function withTheGuestsOwnStartFile({
  command,
  folder,
}: {
  readonly command: string;
  readonly folder: string;
},): string {
  return command.replaceAll(
    START_FILE_OF_THIS_COMPUTER,
    join(
      folder,
      'mvm-start-where-the-run-works',
    ),
  );
}
