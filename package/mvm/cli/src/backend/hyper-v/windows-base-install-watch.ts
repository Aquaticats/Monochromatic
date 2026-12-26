/**
 Watching one Windows base install: waits for PowerShell Direct, watches the
 install disk, saves and keeps a thumbnail picture and names the stall, and
 releases the discs with a restart when a stall reaches the release size.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runOnHost, } from '../hosts/ssh-command-run.ts';
import { hostPath, } from './base-image-facts.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';
import { runHostPowerShell, } from './operations.ts';
import { installWindowsBaseScript, } from './windows-base-scripts.ts';
import { parseWindowsInstallMachineId, } from './windows-base-progress.ts';
import { pressWindowsBootKeyScript, } from './windows-base-wait-script.ts';
import { HYPERV_WINDOWS_INSTALL_MACHINE_NAME, } from './windows-base-facts.ts';
import {
  keepStallPicture,
  parseWindowsDirectLook,
  parseWindowsStallLines,
} from './windows-base-progress.ts';
import { waitWindowsDirectScript, } from './windows-base-wait-script.ts';
import {
  DIRECT_LOOK_MILLISECONDS,
  WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS,
  WINDOWS_BOOT_KEY_SECONDS,
  WINDOWS_DISC_RELEASE_BYTES,
  WINDOWS_INSTALL_MEMORY_GIB,
  WINDOWS_INSTALL_VCPUS,
  WINDOWS_STALL_SECONDS,
} from './windows-base-making.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds in one second.
 */
const MS_PER_SECOND = 1_000;

/**
 Waits for PowerShell Direct to answer the installed guest, watching the
 install disk; saves a thumbnail picture and reports in words when neither the
 disk grows nor PowerShell Direct answers, and releases the discs and restarts
 the machine once a stall reaches the release size.

 @param alias - SSH alias of the host

 @param diskPath - installation disk path on the host

 @param folder - base folder on the host

 @param machineId - Hyper-V identifier of the install machine

 @param now - moment the base was made, naming the picture and script

 @param onLine - one-line progress sink

 @param password - the base's password, handed on standard input only

 @param startedAt - moment the making began

 @returns computer name PowerShell Direct answered with

 @example
 ```ts
 const name = await watchWindowsInstall({ alias: 'win-host', diskPath, folder, machineId, now, onLine, password, startedAt });
 ```
 */
export async function watchWindowsInstall({
  alias,
  diskPath,
  folder,
  machineId,
  now,
  onLine,
  password,
  startedAt,
}: {
  readonly alias: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly machineId: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
  readonly password: string;
  readonly startedAt: number;
},): Promise<string> {
  /**
   Path of the stall picture on the host.
   */
  const stallPicturePath = hostPath({
    parts: [`mvm-windows-stall-${String(now,)}.png`,],
    root: folder,
  },);
  /**
   Path of the wait script on the host, run as a file because its encoded
   text is longer than the Windows command line accepts.
   */
  const waitScriptPath = hostPath({
    parts: [`mvm-windows-wait-${String(now,)}.ps1`,],
    root: folder,
  },);
  await (await import('./create-local-files.ts',)).writeHostBinary({
    alias,
    bytes: new TextEncoder()
      .encode(
        waitWindowsDirectScript({
          diskPath,
          machineId,
          picturePath: stallPicturePath,
          releaseAfterBytes: WINDOWS_DISC_RELEASE_BYTES,
          stallSeconds: WINDOWS_STALL_SECONDS,
          waitSeconds: DIRECT_LOOK_MILLISECONDS / MS_PER_SECOND,
        },),
      ),
    path: waitScriptPath,
  },);
  /**
   Moment the stall was reported last, so one stall is named once.
   */
  let stallReported = false;
  /**
   Computer name PowerShell Direct answered with.
   */
  const readyName = (await (async function waitForAnswer(): Promise<string> {
    while (Date.now() - startedAt < WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS) {
      /**
       What one PowerShell Direct look answered.
       */
      const look = await runOnHost({
        alias,
        deadlineMs: DIRECT_LOOK_MILLISECONDS + 60_000,
        input: `${password}\n`,
        words: [
          'powershell',
          '-NoProfile',
          '-NonInteractive',
          '-ExecutionPolicy',
          'Bypass',
          '-File',
          powerShellSingleQuoted(waitScriptPath,),
        ],
      },);
      /**
       The look's kind.
       */
      const parsed = parseWindowsDirectLook(look.stdout,);
      /**
       What the stall, picture and disc lines said.
       */
      const lines = parseWindowsStallLines(look.stdout,);
      if (lines.discsReleased !== undefined)
        onLine(`emptied the discs and set the boot order to ${lines.discsReleased} on host ${alias} once the install disk passed ${String(WINDOWS_DISC_RELEASE_BYTES,)} bytes`,);
      if (lines.discsFailed === true)
        onLine(`could not empty the discs or change the boot order on host ${alias}: the install disk passed ${String(WINDOWS_DISC_RELEASE_BYTES,)} bytes`,);
      if (look.stdout.includes('RESTARTED ',))
        onLine(`restarted the install machine on host ${alias} from its disk after emptying the discs`,);
      if ((lines.stallSeconds !== undefined) && (!stallReported)) {
        stallReported = true;
        /**
         Kept copy of the stall picture, empty when it could not be brought over.
         */
        let keptPicture = '';
        if (lines.picturePath !== undefined) {
          try {
            keptPicture = await keepStallPicture({
              alias,
              hostPath: lines.picturePath,
              moment: Date.now(),
            },);
          }
          catch (error: unknown) {
            keptPicture = `could not be brought over: ${caughtValueText(error,)}`;
          }
        }
        onLine(`waiting on host ${alias}: the install disk (${String(lines.stallDiskBytes ?? -1,)} bytes) has not grown and PowerShell Direct has not answered for ${String(lines.stallSeconds,)} s`
          + (keptPicture === '' ? '' : `; thumbnail of the machine saved at ${keptPicture}`)
          + (lines.pictureFailed === undefined ? '' : `; thumbnail failed: ${lines.pictureFailed}`),);
      }
      if (parsed.kind === 'gone')
        throw new Error(`the Windows base install machine ${machineId} on host ${alias} vanished before PowerShell Direct answered`,);
      if (parsed.kind === 'ready')
        return parsed.computer;
      if ((look.status !== 0) && (look.stdout.trim() === '')) {
        tagged({
          tag: watchWindowsInstall.name,
          l,
        },)
          .warn(`one PowerShell Direct look on host ${alias} failed with status ${String(look.status,)}: ${look.stderr
            .trim()}`,);
      }
    }
    throw new Error(`Windows Setup on host ${alias} did not answer PowerShell Direct within ${String(WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS / MS_PER_SECOND,)} s`,);
  })());
  onLine(`Windows Setup on host ${alias} answers PowerShell Direct: ${readyName}`,);
  return readyName;
}

/**
 Makes and starts the temporary install machine, presses the boot key until
 Setup writes to its disk, and answers the disk path, folder and identifier.

 @param alias - SSH alias of the host

 @param answerIsoPath - answer ISO path on the host

 @param folder - base folder on the host

 @param isoPath - evaluation ISO path on the host

 @param onLine - one-line progress sink

 @returns installation disk path, folder and machine identifier

 @example
 ```ts
 const made = await startWindowsBaseInstall({ alias: 'win-host', answerIsoPath, folder, isoPath, onLine });
 ```
 */
export async function startWindowsBaseInstall({
  alias,
  answerIsoPath,
  folder,
  isoPath,
  onLine,
}: {
  readonly alias: string;
  readonly answerIsoPath: string;
  readonly folder: string;
  readonly isoPath: string;
  readonly onLine: (line: string,) => void;
},): Promise<{
  readonly diskPath: string;
  readonly installFolder: string;
  readonly machineId: string;
}> {
  /**
   Folder of the temporary installation machine.
   */
  const installFolder = hostPath({
    parts: ['mvm-windows-install',],
    root: folder,
  },);
  /**
   Path of the installation disk inside that folder.
   */
  const diskPath = hostPath({
    parts: ['disk.vhdx',],
    root: installFolder,
  },);
  /**
   What the install script answered.
   */
  const installed = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script: installWindowsBaseScript({
      answerIsoPath,
      diskPath,
      folder: installFolder,
      isoPath,
      machineName: HYPERV_WINDOWS_INSTALL_MACHINE_NAME,
      memoryGiB: WINDOWS_INSTALL_MEMORY_GIB,
      vcpus: WINDOWS_INSTALL_VCPUS,
    },),
  },);
  if (installed.status !== 0) {
    throw new Error(`starting the Windows base install on host ${alias} failed with status ${String(installed.status,)}: ${installed.stderr
      .trim()}`,);
  }
  /**
   Hyper-V identifier of the temporary install machine.
   */
  const machineId = parseWindowsInstallMachineId(installed.stdout,);
  onLine(`installing Windows on host ${alias} in machine ${machineId}`,);
  /**
   What the boot key press answered.
   */
  const pressed = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script: pressWindowsBootKeyScript({
      diskPath,
      machineId,
      seconds: WINDOWS_BOOT_KEY_SECONDS,
    },),
  },);
  if ((pressed.status !== 0) || (!pressed.stdout.includes('BOOTKEY_DONE',))) {
    onLine(`pressing the boot key on host ${alias} ended with status ${String(pressed.status,)}: ${pressed.stderr
      .trim()}`,);
  }
  return {
    diskPath,
    installFolder,
    machineId,
  };
}
