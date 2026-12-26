/**
 Starting the temporary Windows base install machine and waiting for PowerShell
 Direct to answer it, keeping a stall thumbnail and naming what it waits for.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runHostPowerShell, } from './operations.ts';
import {
  HYPERV_WINDOWS_INSTALL_MACHINE_NAME,
  windowsIsoPathOf,
} from './windows-base-facts.ts';
import {
  installWindowsBaseScript,
  parseWindowsInstallMachineId,
  pressWindowsBootKeyScript,
  waitWindowsDirectScript,
} from './windows-base-scripts.ts';
import {
  parseWindowsDirectLook,
  parseWindowsStallLines,
} from './windows-direct-look.ts';
import { keepStallPicture, } from './windows-stall-picture.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Memory of the base installation machine, in gibibytes, the size the trial's
 Windows machine had.
 */
const WINDOWS_INSTALL_MEMORY_GIB = 4;

/**
 Processors of the base installation machine, the count the trial's Windows
 machine had.
 */
const WINDOWS_INSTALL_VCPUS = 4;

/**
 Seconds the boot key is pressed for, the trial's own span.
 */
const WINDOWS_BOOT_KEY_SECONDS = 20;

/**
 Milliseconds in one second.
 */
const MS_PER_SECOND = 1_000;

/**
 Millisecond bound of one PowerShell Direct look.
 */
/**
 Extra time given past one look's own bound for the host call to answer.
 */
const DEADLINE_SLACK_MILLISECONDS = 60_000;

export const DIRECT_LOOK_MILLISECONDS: number = 240_000;

/**
 How long a base install may take, start to PowerShell Direct answer, in
 milliseconds. The evidence page's install answered after 9 minutes 39
 seconds on a slow trial machine and after about 2 and a half minutes on the
 real one; the bound leaves room for a slower disk.
 */
export const WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS: number = 1_800_000;

/**
 Seconds without the install disk growing and without a PowerShell Direct
 answer before the maker takes a thumbnail picture of the machine and says
 what it waits for. A stretch this long inside Windows Setup is a stall.
 */
export const WINDOWS_STALL_SECONDS = 90;

/**
 Disk bytes past which the maker empties both disc drives and boots the hard
 disk first, so Setup's first reboot cannot wait at a disc. Measured on
 2026-12-26: Setup's first reboot stalled at the evaluation ISO's
 `Press any key` prompt; the maker changes the boot order at 1 GiB.
 */
export const WINDOWS_DISC_RELEASE_BYTES = 1_073_741_824;

//endregion Constants

//region Waiting for the install

/**
 Starts the temporary Windows base install machine, presses the boot key and
 waits for PowerShell Direct to answer, answering the machine's identifier.

 @param alias - SSH alias of the host

 @param answerIsoPath - answer ISO path on the host

 @param diskPath - installation disk path

 @param folder - installation attempt folder

 @param isoPath - evaluation ISO path on the host

 @param password - base password handed on standard input alone

 @param stallPicturePath - picture path on the host for a stall

 @param startedAt - moment the base making began

 @param onLine - one-line progress sink

 @returns Hyper-V identifier of the temporary install machine

 @example
 ```ts
 await waitWindowsBaseInstall({ alias: 'win-host', answerIsoPath: 'C:\\b\\a.iso', diskPath: 'C:\\b\\d.vhdx', folder: 'C:\\b\\mvm-windows-install', isoPath: 'C:\\b\\w.iso', password, stallPicturePath: 'C:\\b\\s.png', startedAt: Date.now(), onLine: function say() {} });
 ```
 */
export async function waitWindowsBaseInstall({
  alias,
  answerIsoPath,
  diskPath,
  folder,
  isoPath,
  onLine,
  password,
  stallPicturePath,
  startedAt,
}: {
  readonly alias: string;
  readonly answerIsoPath: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly isoPath: string;
  readonly onLine: (line: string,) => void;
  readonly password: string;
  readonly stallPicturePath: string;
  readonly startedAt: number;
},): Promise<string> {
  /**
   What the install script answered.
   */
  const installed = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script: installWindowsBaseScript({
      answerIsoPath,
      diskPath,
      folder,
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
  await runHostPowerShell({
    alias,
    deadlineMs: 60_000,
    script: pressWindowsBootKeyScript({
      machineId,
      seconds: WINDOWS_BOOT_KEY_SECONDS,
    },),
  },);
  /**
   Moment the stall was reported last, so one stall is named once.
   */
  const stall: { reported: boolean; } = { reported: false, };
  while ((Date.now() - startedAt) < WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS) {
    /**
     What one PowerShell Direct look answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one PowerShell Direct look at a time
    const look = await runHostPowerShell({
      alias,
      deadlineMs: DIRECT_LOOK_MILLISECONDS + DEADLINE_SLACK_MILLISECONDS,
      input: `${password}\n`,
      script: waitWindowsDirectScript({
        diskPath,
        machineId,
        picturePath: stallPicturePath,
        releaseAfterBytes: WINDOWS_DISC_RELEASE_BYTES,
        stallSeconds: WINDOWS_STALL_SECONDS,
        waitSeconds: DIRECT_LOOK_MILLISECONDS / MS_PER_SECOND,
      },),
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
    if ((lines.stallSeconds !== undefined) && (!stall.reported)) {
      stall.reported = true;
      /**
       Kept copy of the stall picture, empty when it could not be brought over.
       */
      let keptPicture = '';
      if (lines.picturePath !== undefined) {
        try {
          // oxlint-disable-next-line no-await-in-loop -- one picture is kept at the stall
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
      onLine(`waiting on host ${alias}: the install disk (${String(lines.stallDiskBytes ?? (-1),)} bytes) has not grown and PowerShell Direct has not answered for ${String(lines.stallSeconds,)} s${
         keptPicture === '' ? '' : `; thumbnail of the machine saved at ${keptPicture}`
         }${lines.pictureFailed === undefined ? '' : `; thumbnail failed: ${lines.pictureFailed}`}`,);
    }
    if (parsed.kind === 'gone')
      throw new Error(`the Windows base install machine ${machineId} on host ${alias} vanished before PowerShell Direct answered`,);
    if (parsed.kind === 'ready') {
      onLine(`Windows Setup on host ${alias} answers PowerShell Direct: ${parsed.computer}`,);
      return machineId;
    }
    if ((look.status !== 0) && (look.stdout
      .trim()
      === '')) {
      tagged({
        tag: waitWindowsBaseInstall.name,
        l,
      },)
        .warn(`one PowerShell Direct look on host ${alias} failed with status ${String(look.status,)}: ${look.stderr
          .trim()}`,);
    }
  }
  throw new Error(`Windows Setup on host ${alias} did not answer PowerShell Direct within ${String(WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS / MS_PER_SECOND,)} s`,);
}

//endregion Waiting for the install

/**
 Reads the evaluation ISO path of a base folder, re-exported for the maker.

 @param folder - base folder

 @returns ISO path

 @example
 ```ts
 windowsBaseIsoPathOf('C:\\b');
 ```
 */
export function windowsBaseIsoPathOf(folder: string,): string {
  return windowsIsoPathOf(folder,);
}
