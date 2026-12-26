/**
 Making one Windows base on a Hyper-V host: keeps Microsoft's evaluation ISO
 on the host, installs Windows without a person into a temporary machine from
 that ISO and an answer ISO, watches the install disk and PowerShell Direct,
 takes and keeps a thumbnail picture when neither moves, shuts the guest down,
 finishes the base disk, hashes it, sets it read-only, writes its record and
 stores the base password.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { writeHostText, } from '../hosts/host-files.ts';
import { IMAGES, } from '../../registry.ts';
import {
  baseFileNameAtWindows,
  makeWindowsBasePassword,
  windowsIsoPathOf,
} from './windows-base-facts.ts';
import {
  hostPath,
  makingPathOf,
  recordPathOf,
  type HyperVBaseMaking,
} from './base-image-facts.ts';
import { runHostPowerShell, } from './operations.ts';
import { downloadWindowsIsoScript, } from './windows-base-scripts.ts';
import { finishWindowsBaseRun, } from './windows-base-finish-run.ts';
import { waitWindowsBaseInstall, } from './windows-base-install-run.ts';

export {
  DIRECT_LOOK_MILLISECONDS,
  WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS,
  WINDOWS_DISC_RELEASE_BYTES,
  WINDOWS_STALL_SECONDS,
} from './windows-base-install-run.ts';
export {
  parseWindowsDirectLook,
  parseWindowsStallLines,
  type WindowsDirectLook,
  type WindowsStallLines,
} from './windows-direct-look.ts';
export {
  keepStallPicture,
  readHostFileBytes,
} from './windows-stall-picture.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Computer name the base's guest carries.
 */
export const WINDOWS_BASE_COMPUTER_NAME: string = 'mvm-win-base';

/**
 How long PowerShell Direct may take, up to a fresh boot, before a create
 refuses. The trial's clone answered after 33.1 seconds.
 */
export const HYPERV_WINDOWS_DIRECT_MILLISECONDS: number = 180_000;

//endregion Constants

//region Making the base

/**
 Makes one Windows base on the host under the hold.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param now - moment the base is made

 @param onLine - one-line progress sink

 @returns the base path on the host

 @example
 ```ts
 const basePath = await makeWindowsBase({
   alias: 'win-host',
   folder: 'C:\\ProgramData\\mvm\\base',
   now: Date.now(),
   onLine: function say(line) { console.log(line); },
 });
 ```
 */
export async function makeWindowsBase({
  alias,
  folder,
  now,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
},): Promise<string> {
  /**
   Moment the making began.
   */
  const startedAt = Date.now();
  /**
   File name of this base.
   */
  const fileName = baseFileNameAtWindows(new Date(now,),);
  /**
   Final base path on the host.
   */
  const finalPath = hostPath({
    parts: [fileName,],
    root: folder,
  },);
  /**
   Record path on the host.
   */
  const recordPath = recordPathOf(finalPath,);
  /**
   Making record path.
   */
  const makingPath = makingPathOf(folder,);
  /**
   Registry entry of the Windows evaluation image.
   */
  const spec = IMAGES.windows;
  if ((spec === undefined) || (spec.osFamily !== 'windows'))
    throw new Error('the image registry has no Windows evaluation image entry',);
  if (spec.integrity
    .algorithm
    !== 'sha256')
    throw new Error(`the Windows evaluation image uses a digest mvm cannot check: ${spec.integrity
      .algorithm}`,);
  onLine(`making the Windows Hyper-V base ${fileName} on host ${alias}`,);
  /**
   Making record written before any download or install.
   */
  const making: HyperVBaseMaking = {
    fileName,
    startedAt: new Date(startedAt,)
      .toISOString(),
  };
  await writeHostText({
    alias,
    os: 'windows',
    path: makingPath,
    text: JSON.stringify(making,),
  },);
  /**
   Path of the kept evaluation ISO on the host.
   */
  const isoPath = windowsIsoPathOf(folder,);
  /**
   What keeping the ISO answered.
   */
  const isoAnswer = await runHostPowerShell({
    alias,
    deadlineMs: 3_600_000,
    script: downloadWindowsIsoScript({
      isoPath,
      sha256: spec.integrity
        .hex,
      url: spec.url,
    },),
  },);
  if ((isoAnswer.status !== 0)
    || (!((isoAnswer.stdout
      .includes('ISO_PRESENT',))
      || (isoAnswer.stdout
        .includes('ISO_DOWNLOADED',))))) {
    throw new Error(`keeping the evaluation ISO on host ${alias} failed: ${isoAnswer.stderr
      .trim()} ${isoAnswer.stdout
        .trim()}`,);
  }
  /**
   Password made for this base, never logged or placed on a command line.
   */
  const password = makeWindowsBasePassword();
  /**
   Path of the answer ISO on the host.
   */
  const answerIsoPath = hostPath({
    parts: [`mvm-windows-answer-${String(now,)}.iso`,],
    root: folder,
  },);
  /**
   Answer ISO bytes carrying the answer file with the base's password.
   */
  const answerIso = (await import('./windows-base-answer.ts',)).windowsBaseAnswerIso({
    hostname: WINDOWS_BASE_COMPUTER_NAME,
    password,
  },);
  /**
   Uploads the answer ISO beside the base folder, through scp and not an
   argument.
   */
  await (await import('./create-local-files.ts',)).writeHostBinary({
    alias,
    bytes: answerIso,
    path: answerIsoPath,
  },);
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
   Path of the stall picture on the host.
   */
  const stallPicturePath = hostPath({
    parts: [`mvm-windows-stall-${String(now,)}.png`,],
    root: folder,
  },);
  /**
   Hyper-V identifier of the temporary install machine.
   */
  const machineId = await waitWindowsBaseInstall({
    alias,
    answerIsoPath,
    diskPath,
    folder: installFolder,
    isoPath,
    onLine,
    password,
    stallPicturePath,
    startedAt,
  },);
  await finishWindowsBaseRun({
    alias,
    answerIsoPath,
    baseFolder: folder,
    diskPath,
    fileName,
    finalPath,
    folder: installFolder,
    machineId,
    now,
    onLine,
    password,
    recordPath,
    startedAt,
  },);
  return finalPath;
}

//endregion Making the base
