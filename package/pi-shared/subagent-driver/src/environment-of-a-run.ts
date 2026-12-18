/**
 What one run's Pi is started with: the driver's own environment with every credential-named variable and every variable naming the
 owner's desktop display removed, the variables that name the run's temporary folder, the stand-ins for the two service-manager
 tools which come first on its `PATH`, and the folders its guard may not change, which is also where the guard's extension is read
 from.

 Kept in a file of its own so the whole of a run's start reads one line of it, and so neither list outgrows the line budget a file
 is allowed.

 @module
 */

import { armingOfTheMainCheckoutGuard, } from './arming-the-main-checkout-guard-of-a-run.ts';
import {
  CARGO_SHADOW_PRIVATE_CARGO_STATE_VARIABLE,
  cargoShadowPrivateCargoStateOfARun,
} from './cargo-shadow-private-state-of-a-run.ts';
import { endedCommandNoticeArguments, } from './ended-command-notice-in-pi.ts';
import {
  ENDED_COMMAND_NOTICE_VARIABLE,
  endedCommandsFileIn,
} from './ended-commands-file-of-a-run.ts';
import { armingOfTheStandIns, } from './arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.ts';
import type { PiRecord, } from './driver-types.ts';
import {
  type EnvironmentWithoutCredentials,
  stripCredentialsFromEnvironment,
} from './environment-without-credentials.ts';
import { variablesNamingTemporaryFolder, } from './temporary-folder-of-a-run.ts';

//region Types

/**
 What a run's Pi starts with, and the words that load the extension refusing a change of the main checkout.
 */
export type EnvironmentOfARun = {
  /**
   The environment Pi inherits.
   */
  readonly environment: NodeJS.ProcessEnv;

  /**
   The words added to Pi's command line for the guard's extension and the notice of an ended command.
   */
  readonly piArguments: readonly string[];
};

//endregion Types

//region Building it

/**
 Builds the environment of one run, noting what was taken from the driver's own and which folders the guard holds.

 A credential-named variable is removed for the reason `environment-without-credentials.ts` gives: Pi hands each command the whole
 of its own environment, and everything a command prints reaches a model provider. The variables naming the owner's desktop display
 are removed there too, so no program a run starts can open a window on the owner's desktop. The temporary folder is named here so no caller
 passes `TMPDIR` by hand and one run's files live in one folder; the path named is the short one that stands for that folder, so a
 program that binds a unix socket under its temporary folder binds it under a path short enough for the socket
 (`short-path-to-the-temporary-folder-of-a-run.ts`). The guard's folders are named here because a run works in a worktree, and its
 repository's main checkout is read-only for it.

 @param environment - the driver's own environment

 @param temporaryFolder - the short path a program started by this run is handed for its temporary files

 @param workingFolder - the folder this run's Pi works in, which is its worktree

 @param runFolder - the folder this run writes, which holds the stand-ins' links and the file a refused call is noted in

 @param folder - the folder the driver's own entry is in, which the guard's extension and the stand-ins' entry sit beside

 @param note - where the run's feed says what was taken away and which folders the guard holds

 @returns what Pi is started with, and the guard's words for its command line

 @example
 ```ts
 const started = await environmentOfARun({ environment: process.env, temporaryFolder: '/tmp/run', workingFolder: '/repo/pi-a', runFolder: '/runs/copy-route-4', folder: import.meta.dirname, note });
 ```
 */
export async function environmentOfARun({
  environment,
  temporaryFolder,
  workingFolder,
  runFolder,
  folder,
  note,
}: {
  readonly environment: NodeJS.ProcessEnv;
  readonly temporaryFolder: string;
  readonly workingFolder: string;
  readonly runFolder: string;
  readonly folder: string;
  readonly note: (entry: PiRecord,) => void;
},): Promise<EnvironmentOfARun> {
  /**
   The driver's own environment without the variables whose names mark a credential or name the owner's desktop display.
   */
  const givenToPi: EnvironmentWithoutCredentials = stripCredentialsFromEnvironment({ environment, },);
  /**
   What this run's guard holds, read from the worktree it works in, and the words that load its extension.
   */
  const guardArming = await armingOfTheMainCheckoutGuard({
    workingFolder,
    folder,
    note,
  },);
  /**
   The words that load the extension handing the agent the sentence of a command the driver ended, which sit after the guard's.
   */
  const noticeArguments = await endedCommandNoticeArguments({ folder, },);
  note({
    kind: 'environment',
    removedNames: givenToPi.removedNames,
  },);
  /**
   The stand-ins for `systemctl` and `systemd-run`, which go first on this run's `PATH` so that a typed call and a call a program of
   the run's makes both reach them: the two routes by which a request to the system service manager reached the owner's desktop on
   2026-11-22 and 2026-11-29.
   */
  const standIns = await armingOfTheStandIns({
    runFolder,
    folder,
    pathOfTheRun: givenToPi.environment
      .PATH
      ?? '',
    note,
  },);
  return {
    environment: {
      ...givenToPi.environment,
      ...variablesNamingTemporaryFolder({ folder: temporaryFolder, },),
      ...guardArming.environment,
      ...standIns.environment,
      [CARGO_SHADOW_PRIVATE_CARGO_STATE_VARIABLE]: cargoShadowPrivateCargoStateOfARun({ runFolder, },),
      [ENDED_COMMAND_NOTICE_VARIABLE]: endedCommandsFileIn({ runFolder, },),
    },
    piArguments: [
      ...guardArming.piArguments,
      ...noticeArguments,
    ],
  };
}

//endregion Building it
