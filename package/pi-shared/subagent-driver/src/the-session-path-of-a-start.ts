/**
 The `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started the launcher.

 @module
 */

import {
  env,
} from 'node:process';
import { join, } from 'node:path';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import {
  NO_SUCH_PROGRAM,
  programOnAPath,
} from './program-on-a-path.ts';
import { requiredOutputOf, } from './required-output-of-a-command.ts';
import type { RunCommand, } from './run-command.ts';

//region Constants

/**
 The environment launcher command a checkout installs on `PATH`, when it has one.
 */
export const LAUNCHER_PROGRAM = 'launcher';

/**
 The launcher source entry inside this repository, run by the node this command already runs on when no launcher
 command is on `PATH`.
 */
const LAUNCHER_ENTRY_PARTS: readonly string[] = [
  'package',
  'environment',
  'launcher',
  'src',
  'bin',
  'launcher.ts',
];

//endregion Constants

//region The launcher invocation

/**
 What runs the environment launcher: the command on `PATH`, or this repository's own launcher source run by node.

 @param checkoutFolder - the folder the session's environment belongs to, whose checkout declares the entries

 @returns the command and the words before the launcher's own command

 @example
 ```ts
 const launcher = await launcherInvocationOf({ checkoutFolder: '/repo', });
 ```
 */
async function launcherInvocationOf({
  checkoutFolder,
}: {
  readonly checkoutFolder: string;
},): Promise<{
  readonly command: string;
  readonly words: readonly string[];
}> {
  /**
   Whether the search path holds the launcher command.
   */
  const onPath = await programOnAPath({
    name: LAUNCHER_PROGRAM,
    path: env.PATH ?? '',
    folder: checkoutFolder,
  },);
  if (onPath !== NO_SUCH_PROGRAM) {
    return {
      command: LAUNCHER_PROGRAM,
      words: [],
    };
  }
  /**
   The checkout this package's own code lies in, whose launcher source runs when no command is on `PATH`.
   */
  const ownCheckout = await checkoutFolderOf({ from: import.meta.dirname, },);
  return {
    command: process.execPath,
    words: [join(
      ownCheckout,
      ...LAUNCHER_ENTRY_PARTS,
    ),],
  };
}

//endregion The launcher invocation

/**
 Reads the `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started this command.

 It is read before any check that asks about the session, and reading it makes nothing: it is one question of the environment
 the run is about to be started with, and a start refused after it leaves no worktree, no run folder and no unit.

 @param run - how a command is run, which a test replaces

 @param checkoutFolder - the folder the session's environment is read in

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
   What runs the environment launcher.
   */
  const launcher = await launcherInvocationOf({ checkoutFolder, },);
  /**
   The `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started this command.

   It is read before any check that asks about the session, and reading it makes nothing: it is one question of the environment
   the run is about to be started with, and a start refused after it leaves no worktree, no run folder and no unit.
   */
  const sessionPath = await requiredOutputOf({
    run,
    command: launcher.command,
    words: [
      ...launcher.words,
      'exec',
      '--',
      'printenv',
      'PATH',
    ],
    folder: checkoutFolder,
  },);
  return sessionPath;
}
