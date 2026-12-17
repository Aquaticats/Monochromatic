/**
 The `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started the launcher.

 @module
 */

import { requiredOutputOf, } from './required-output-of-a-command.ts';
import type { RunCommand, } from './run-command.ts';

/**
 Reads the `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started this command.

 It is read before any check that asks about the session, and reading it makes nothing: it is one question of the mise environment
 the run is about to be started with, and a start refused after it leaves no worktree, no run folder and no unit.

 @param run - how a command is run, which a test replaces

 @param checkoutFolder - the folder the mise environment is read in

 @returns the `PATH` the session's own processes get

 @example
 ```ts
 const path = await sessionPathOfAStart({ run: runCommandWithChildProcess, checkoutFolder: '/repo', },);
 ```
 */
export async function sessionPathOfAStart({
  run,
  checkoutFolder,
}: {
  readonly run: RunCommand;
  readonly checkoutFolder: string;
},): Promise<string> {
  /**
   The `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started this command.

   It is read before any check that asks about the session, and reading it makes nothing: it is one question of the mise
   environment the run is about to be started with, and a start refused after it leaves no worktree, no run folder and no unit.
   */
  const sessionPath = await requiredOutputOf({
    run,
    command: 'mise',
    words: [
      'exec',
      '--',
      'printenv',
      'PATH',
    ],
    folder: checkoutFolder,
  },);
  return sessionPath;
}
