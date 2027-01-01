/**
 The Hyper-V port of the provider-neutral `run-commit` core: a fresh Linux
 machine made through the same `create` the backend uses (with the deadline task
 that ends it), the shared guest script streamed over the relay's SSH as root,
 files pulled as root, and the machine ended by its note's identifier and folder.

 No template is kept between runs: the machine starts fresh from the read-only
 Ubuntu base each time, and no child disk is saved as a template. The port's
 shared signal handling and contract live in `../host-run-commit/port.ts`.

 @module
 */

import {
  validateName,
  VM_PREFIX,
} from '../../config.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { createHostRunCommitPort, } from '../host-run-commit/port.ts';
import type { RunCommitPort, } from '../run-commit/port.ts';
import { RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS, } from '../run-commit/connection-gave-up.ts';
import { createWindowsHyperVMachine, } from './windows-machine.ts';
import {
  requireWindowsRunCommitBase,
} from './windows-run-commit-base.ts';
import {
  WINDOWS_RUN_COMMIT_COMMAND_PATH,
  WINDOWS_RUN_COMMIT_REPOSITORY_DIR,
  WINDOWS_RUN_COMMIT_SETUP_PATH,
  windowsRunCommitCommand,
  windowsRunCommitScriptBytes,
  windowsRunCommitSetupScript,
} from './windows-run-commit-scripts.ts';
import { WindowsMachineCommandLostError, } from './windows-machine-exec.ts';
import { hyperVDataDir, } from './local-paths.ts';
import {
  hyperVPullFile,
  hyperVPushFile,
  hyperVStreamExec,
} from './run-command.ts';
import { endOneNotedMachine, } from './destroy.ts';
import {
  hyperVHostAlias,
  readHyperVNotes,
} from './operations.ts';
import { createHyperVMachine, } from './create-machine.ts';

//region Constants

/**
 How long a Hyper-V machine made for one command lives before its scheduled task
 ends it, whatever became of the command or of this process.

 One day, the same reason as the rented providers' one-command end: jobs of two
 hours are ordinary in this repository, and a machine left by a killed run costs
 local disk and memory rather than money, but must still end without this
 computer.
 */
export const HYPER_V_RUN_COMMIT_DELETE_AFTER = '24h';

//endregion Constants

//region Helpers

/**
 Ends the machine one run-commit name stands for on the host, through the note
 that the create wrote, and answers once the host proved it gone.

 @param host - host alias the run named, when any

 @param name - machine name without mvm's prefix

 @throws Error when a note of the name stands and its machine could not be proved gone
 */
async function endRunCommitMachine({
  host,
  name,
}: {
  readonly host?: string;
  readonly name: string;
},): Promise<void> {
  /**
   Host alias the machine stands on.
   */
  const alias = await hyperVHostAlias(host === undefined ? {} : { host, },);
  /**
   Notes standing on that host.
   */
  const notes = await readHyperVNotes(alias,);
  /**
   Note of this run's machine, when it still stands.
   */
  const note = notes.find(function sameName(entry,) {
    return entry.name === name;
  },);
  if (note === undefined)
    return;
  await endOneNotedMachine({
    alias,
    note,
  },);
}

//endregion Helpers

//region Port

/**
 Builds one Hyper-V `run-commit` port for one host.

 @param host - host alias the run named, when any

 @returns the port

 @example
 ```ts
 const port = createHyperVRunCommitPort({ host: 'x13-win' });
 ```
 */
export function createHyperVRunCommitPort({
  host,
}: {
  readonly host?: string;
} = {},): RunCommitPort {
  return createHostRunCommitPort({
    extras: { runsCommandsAsRoot: true, },
    fullNameOf(name: string,): string {
      return `${VM_PREFIX}${name}`;
    },
    kind: 'hyper-v',
    label: 'Hyper-V',
    operations: {
      async createMachine(request,) {
        return await createHyperVMachine({
          deleteAfter: HYPER_V_RUN_COMMIT_DELETE_AFTER,
          ...(host === undefined ? {} : { host, }),
          ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
          name: request.name,
          ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
        },);
      },
      async destroyMachine({ name, },) {
        await endRunCommitMachine({
          ...(host === undefined ? {} : { host, }),
          name,
        },);
      },
      async pullFile({
        guestPath,
        name,
      },) {
        return await hyperVPullFile({
          asRoot: true,
          guestPath,
          ...(host === undefined ? {} : { host, }),
          name,
        },);
      },
      async streamCommand({
        name,
        signal,
        words,
      },) {
        return await hyperVStreamExec({
          ...(host === undefined ? {} : { host, }),
          name,
          ...(signal === undefined ? {} : { signal, }),
          words: [
            'sudo',
            '--non-interactive',
            '--',
            ...words,
          ],
        },);
      },
    },
    validateName,
  },);
}

/**
 Pushes one Windows run-commit phase script into the machine as a file so a
 long script or caller command stays under Windows' command line limit.

 @param guestPath - guest file path this phase's script is pushed to

 @param host - host alias the run named, when any

 @param name - machine name without mvm's prefix

 @param script - PowerShell script text
 */
async function pushWindowsRunCommitScript({
  guestPath,
  host,
  name,
  script,
}: {
  readonly guestPath: string;
  readonly host?: string;
  readonly name: string;
  readonly script: string;
},): Promise<void> {
  /**
   Folder under mvm's Hyper-V data holding the script scratch folders.
   */
  const scriptsFolder = join(
    hyperVDataDir(),
    'run-commit-scripts',
  );
  await mkdir(
    scriptsFolder,
    {
      mode: 0o700,
      recursive: true,
    },
  );
  /**
   Local scratch folder holding this phase's script for its push.
   */
  const folder = await mkdtemp(
    join(
      scriptsFolder,
      'script-',
    ),
  );
  /**
   Cleanup removing this phase's local scratch folder when the call ends.
   */
  await using _cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Local file holding the script.
   */
  const scriptPath = join(
    folder,
    'script.ps1',
  );
  await writeFile(
    scriptPath,
    windowsRunCommitScriptBytes(script,),
  );
  await hyperVPushFile({
    guestPath,
    ...(host === undefined ? {} : { host, }),
    hostPath: scriptPath,
    name,
  },);
}

/**
 Builds one Hyper-V `run-commit` port for a Windows machine: a fresh Windows
 machine from the dev-tools base, PowerShell checkout and command scripts, and
 a lost connection reported as an unknown result.

 @param host - host alias the run named, when any

 @returns the port

 @example
 ```ts
 const port = createHyperVRunCommitWindowsPort({ host: 'x13-win' });
 ```
 */
export function createHyperVRunCommitWindowsPort({
  host,
}: {
  readonly host?: string;
} = {},): RunCommitPort {
  return createHostRunCommitPort({
    extras: {
      guestCheckoutDir: WINDOWS_RUN_COMMIT_REPOSITORY_DIR,
      guestPathStyle: 'windows',
      normalUserRefusal: 'Windows has no normal Linux user account with sudo',
      guestScriptsOf({
        source,
        words,
      },) {
        return {
          commandScript: windowsRunCommitCommand({ words, },),
          script: '',
          setupScript: windowsRunCommitSetupScript({ source, },),
        };
      },
      guestScriptWordsOf(script: string,) {
        return [script,];
      },
      templateBeforeCommand: true,
      writesGuestMetrics: false,
    },
    fullNameOf(name: string,): string {
      return `${VM_PREFIX}${name}`;
    },
    kind: 'hyper-v',
    label: 'Hyper-V Windows',
    operations: {
      async createMachine(request,) {
        /**
         Alias of the host the machine stands on.
         */
        const alias = await hyperVHostAlias(host === undefined ? {} : { host, },);
        await requireWindowsRunCommitBase({ alias, },);
        return await createWindowsHyperVMachine({
          deleteAfter: HYPER_V_RUN_COMMIT_DELETE_AFTER,
          ...(host === undefined ? {} : { host, }),
          ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
          name: request.name,
          ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
        },);
      },
      async destroyMachine({ name, },) {
        await endRunCommitMachine({
          ...(host === undefined ? {} : { host, }),
          name,
        },);
      },
      async pullFile({
        guestPath,
        name,
      },) {
        return await hyperVPullFile({
          guestPath,
          ...(host === undefined ? {} : { host, }),
          name,
        },);
      },
      async streamCommand({
        name,
        signal,
        words,
      },) {
        return await hyperVStreamExec({
          ...(host === undefined ? {} : { host, }),
          name,
          ...(signal === undefined ? {} : { signal, }),
          words,
        },);
      },
      async streamCommandOutcome({
        name,
        phase,
        signal,
        words,
      },) {
        /**
         Guest path the pushed phase script is launched from, empty when words run directly.
         */
        const pushedPath = await (async function pushedScriptPath(): Promise<string> {
          if (phase === undefined)
            return '';
          if (words.length !== 1)
            return '';
          /**
           Script text this phase runs.
           */
          const [script,] = words;
          if (script === undefined)
            return '';
          /**
           Guest file path this phase's script is pushed to and run from.
           */
          const guestPath = (phase === 'setup')
            ? WINDOWS_RUN_COMMIT_SETUP_PATH
            : WINDOWS_RUN_COMMIT_COMMAND_PATH;
          await pushWindowsRunCommitScript({
            guestPath,
            ...(host === undefined ? {} : { host, }),
            name,
            script,
          },);
          return guestPath;
        })();
        /**
         Words the guest runs, from the pushed file or directly.
         */
        const runWords = (pushedPath === '')
          ? words
          : [`& '${pushedPath}'`,];
        try {
          /**
           Exit code the streamed guest script answered.
           */
          const code = await hyperVStreamExec({
            ...(host === undefined ? {} : { host, }),
            name,
            ...(signal === undefined ? {} : { signal, }),
            words: runWords,
          },);
          return {
            code,
            kind: 'exited',
          };
        }
        catch (error: unknown) {
          if ((error instanceof WindowsMachineCommandLostError) && error.started) {
            return {
              code: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
              detail: `the connection to the Windows machine was lost, so the result is unknown: ${caughtValueText(error,)}`,
              kind: 'connection-lost',
            };
          }
          throw error;
        }
      },
    },
    validateName,
  },);
}

//endregion Port
