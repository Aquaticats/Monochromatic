#!/usr/bin/env node

/**
 Gives the cargo-shadow suite's user manager the controllers its delegated-control-group tests need.

 Ubuntu's `user@.service` delegates `pids memory cpu` to an account and not `io`, so a scope made by that user manager
 has no `io.weight` file. This step writes a drop-in that delegates `pids memory cpu io`, reloads the system manager and
 restarts the user manager after linger has started it, so the running manager takes the new delegation. Where this
 machine cannot make, write or reload the drop-in, the step says so in words and lets the suite's own not-run lines name
 the tests the missing controller leaves out.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's Node before any
 workspace dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-cargo-shadow-user-manager-delegation.ts
 ```
 */

import { userInfo, } from 'node:os';

import {
  runProgram,
  runStep,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region The drop-in

/**
 The directory the system manager reads local drop-ins for `user@.service` from.
 */
const DROP_IN_DIRECTORY = '/etc/systemd/system/user@.service.d';

/**
 The drop-in path whose `Delegate=` names the controllers the delegated-control-group tests need.
 */
const DROP_IN_PATH = `${DROP_IN_DIRECTORY}/10-delegate.conf`;

/**
 The drop-in text: `Delegate=` overrides `user@.service`'s `pids memory cpu` list with the same controllers plus `io`.
 */
const DROP_IN_TEXT = '[Service]\nDelegate=pids memory cpu io\n';

//endregion The drop-in

//region Running programs as root

/**
 Runs one program as the runner account's root, keeping its error output in the job log.

 @param args - the program and its arguments

 @param input - text for the program's standard input

 @returns whether the program exited with status 0

 @example
 ```ts
 await asRoot({ args: ['systemctl', 'daemon-reload'] });
 ```
 */
async function asRoot({
  args,
  input,
}: {
  readonly args: readonly string[];
  readonly input?: string;
},): Promise<boolean> {
  /**
   What the program run left.
   */
  const ran = await runProgram({
    file: 'sudo',
    args,
    cwd: process.cwd(),
    ...(input === undefined ? {} : { input, }),
    captureStdout: true,
  },);
  return ran.status === 0;
}

//endregion Running programs as root

//region The step

/**
 Gives this machine's running user manager the io controller, saying in words where it cannot.

 @example
 ```ts
 await giveTheUserManagerTheIoController();
 ```
 */
async function giveTheUserManagerTheIoController(): Promise<void> {
  if (!(await asRoot({
    args: [
      'mkdir',
      '--parents',
      DROP_IN_DIRECTORY,
    ],
  },))) {
    sayOnStandardError(`cargo-shadow suite: this machine could not make ${DROP_IN_DIRECTORY}, so the suite will name any test the missing io controller leaves out`,);
    return;
  }
  if (!(await asRoot({
    args: [
      'tee',
      DROP_IN_PATH,
    ],
    input: DROP_IN_TEXT,
  },))) {
    sayOnStandardError(`cargo-shadow suite: this machine could not write ${DROP_IN_PATH}, so the suite will name any test the missing io controller leaves out`,);
    return;
  }
  if (!(await asRoot({
    args: [
      'systemctl',
      'daemon-reload',
    ],
  },))) {
    sayOnStandardError(`cargo-shadow suite: this machine could not reload the system manager after writing ${DROP_IN_PATH}, so the suite will name any test the missing io controller leaves out`,);
    return;
  }
  /**
   The account's uid.
   */
  const { uid, } = userInfo();
  /**
   The account's user manager unit, which must restart for the reloaded drop-in to take effect.
   */
  const manager = `user@${String(uid,)}.service`;
  if (!(await asRoot({
    args: [
      'systemctl',
      'restart',
      manager,
    ],
  },))) {
    sayOnStandardError(`cargo-shadow suite: this machine could not restart ${manager} after writing ${DROP_IN_PATH}, so the suite will name any test the missing io controller leaves out`,);
    return;
  }
  say(`cargo-shadow suite: ${DROP_IN_PATH} delegates pids memory cpu io to the user manager, and ${manager} was restarted after the reload`,);
}

await runStep(giveTheUserManagerTheIoController,);

//endregion The step
