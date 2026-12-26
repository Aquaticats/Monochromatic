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

import {
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import { IMAGES, } from '../../registry.ts';
import {
  baseFileNameAtWindows,
  HYPERV_WINDOWS_INSTALL_MACHINE_NAME,
  makeWindowsBasePassword,
  windowsCredentialsPathOf,
  windowsIsoPathOf,
} from './windows-base-facts.ts';
import {
  hostPath,
  makingPathOf,
  recordPathOf,
  type HyperVBaseMaking,
  type HyperVBaseRecord,
} from './base-image-facts.ts';
import {
  hashBaseOnHost,
  markReadOnlyOnHost,
} from './base-image-host.ts';
import { runHostPowerShell, } from './operations.ts';
import {
  finishWindowsBaseScript,
  shutdownWindowsGuestScript,
  storeWindowsBaseCredentialsScript,
} from './windows-base-scripts.ts';
import {
  parseWindowsBaseReadySize,
} from './windows-base-progress.ts';
import {
  startWindowsBaseInstall,
  watchWindowsInstall,
} from './windows-base-install-watch.ts';
import { keepWindowsEvaluationIso, } from './windows-base-iso.ts';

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
 Millisecond bound of one PowerShell Direct look.
 */
export const DIRECT_LOOK_MILLISECONDS: number = 240_000;

/**
 How long a base install may take, start to PowerShell Direct answer, in
 milliseconds. The evidence page's install answered after 9 minutes 39
 seconds on a slow trial machine and after about 2 and a half minutes on the
 real one; the bound leaves room for a slower disk.
 */
export const WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS: number = 1_800_000;

/**
 How long PowerShell Direct may take, up to a fresh boot, before a create
 refuses. The trial's clone answered after 33.1 seconds.
 */
export const HYPERV_WINDOWS_DIRECT_MILLISECONDS: number = 180_000;

/**
 Memory of the base installation machine, in gibibytes, the size the trial's
 Windows machine had.
 */
export const WINDOWS_INSTALL_MEMORY_GIB: number = 4;

/**
 Processors of the base installation machine, the count the trial's Windows
 machine had.
 */
export const WINDOWS_INSTALL_VCPUS: number = 4;

/**
 Seconds the boot key may be pressed for at most, twice a second, and only
 while the install disk has not grown past 64 MiB. Measured on 2026-12-26 on
 the real computer: the UEFI disc boot prompt can appear after 10 s, while a
 20 s loop of Enters pressed Windows Setup's Cancel button once the prompt had
 passed and left the machine at the "Are you sure you want to quit?" dialog
 with its disk at 10% complete. Stopping at the first disk write keeps Enters
 off Setup's progress screen.
 */
export const WINDOWS_BOOT_KEY_SECONDS: number = 60;

/**
 Seconds the guest may take to shut down cleanly.
 */
const WINDOWS_GUEST_SHUTDOWN_SECONDS = 180;

/**
 Seconds without the install disk growing and without a PowerShell Direct
 answer before the maker takes a thumbnail picture of the machine and says
 what it waits for. A stretch this long inside Windows Setup is a stall; the
 evidence page's install answered PowerShell Direct 2 min 36 s after the
 machine started and its disk then grew every few seconds.
 */
export const WINDOWS_STALL_SECONDS = 90;

/**
 Disk bytes past which the maker empties both disc drives and boots the hard
 disk first, so Setup's first reboot cannot wait at a disc. Measured on
 2026-12-26: Setup's first reboot stalled at the evaluation ISO's
 `Press any key` prompt, with the install disk at about 9.4 GB; the maker
 changes the boot order at 1 GiB, long after WinPE booted from the disc and
 before that reboot. Zero leaves the discs and boot order alone.
 */
export const WINDOWS_DISC_RELEASE_BYTES = 1_073_741_824;

/**
 Milliseconds in one second.
 */
const MS_PER_SECOND = 1_000;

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
  if (spec.integrity.algorithm !== 'sha256')
    throw new Error(`the Windows evaluation image uses a digest mvm cannot check: ${spec.integrity.algorithm}`,);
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
  await keepWindowsEvaluationIso({
    alias,
    isoPath,
    spec,
  },);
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
   Installation folder, disk path and Hyper-V identifier of the temporary
   machine Windows installs into.
   */
  const {
    diskPath,
    installFolder,
    machineId,
  } = await startWindowsBaseInstall({
    alias,
    answerIsoPath,
    folder,
    isoPath,
    onLine,
  },);
  /**
   Computer name PowerShell Direct answered with.
   */
  const waitScriptPath = hostPath({
    parts: [`mvm-windows-wait-${String(now,)}.ps1`,],
    root: folder,
  },);
  const readyName = await watchWindowsInstall({
    alias,
    diskPath,
    folder,
    machineId,
    now,
    onLine,
    password,
    startedAt,
    waitScriptPath,
  },);
  /**
   What the guest shutdown answered.
   */
  const shutdown = await runHostPowerShell({
    alias,
    deadlineMs: 240_000,
    input: `${password}\n`,
    script: shutdownWindowsGuestScript({
      machineId,
      waitSeconds: WINDOWS_GUEST_SHUTDOWN_SECONDS,
    },),
  },);
  if ((shutdown.status !== 0)
    || (!shutdown.stdout.includes('GUEST_OFF',))) {
    onLine(`the installed guest on host ${alias} did not shut down cleanly within ${String(WINDOWS_GUEST_SHUTDOWN_SECONDS,)} s; the finish step turns the machine off`,);
  }
  /**
   What finishing the base disk answered.
   */
  const finished = await runHostPowerShell({
    alias,
    deadlineMs: 300_000,
    script: finishWindowsBaseScript({
      answerIsoPath,
      diskPath,
      finalPath,
      folder: installFolder,
      waitScriptPath,
    },),
  },);
  if (finished.status !== 0) {
    throw new Error(`finishing the Windows base on host ${alias} failed with status ${String(finished.status,)}: ${finished.stderr
      .trim()}`,);
  }
  /**
   Length of the finished base disk on the host.
   */
  const size = parseWindowsBaseReadySize(finished.stdout,);
  /**
   What storing the base's credentials answered.
   */
  const stored = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    input: `${password}\n`,
    script: storeWindowsBaseCredentialsScript({
      path: windowsCredentialsPathOf(folder,),
    },),
  },);
  if ((stored.status !== 0)
    || (!stored.stdout.includes('CREDENTIALS_STORED',))) {
    throw new Error(`keeping the Windows base password on host ${alias} failed: ${stored.stderr
      .trim()}`,);
  }
  await markReadOnlyOnHost({
    alias,
    deadlineMs: 120_000,
    file: finalPath,
  },);
  /**
   Checksum of the finished base disk on the host.
   */
  const hostSha = await hashBaseOnHost({
    alias,
    deadlineMs: 1_800_000,
    file: finalPath,
  },);
  /**
   Record of the finished base.
   */
  const record: HyperVBaseRecord = {
    fileName,
    madeAt: new Date(now,)
      .toISOString(),
    sha256: hostSha,
    size,
  };
  await writeHostText({
    alias,
    os: 'windows',
    path: recordPath,
    text: JSON.stringify(record,),
  },);
  await removeHostFile({
    alias,
    os: 'windows',
    path: makingPath,
  },);
  /**
   Seconds the making took, to one decimal place.
   */
  const seconds = ((Date.now() - startedAt) / MS_PER_SECOND)
    .toFixed(
    1,
    );
  onLine(`made the Windows Hyper-V base ${fileName} on host ${alias} in ${seconds} s`,);
  return finalPath;
}

//endregion Making the base
