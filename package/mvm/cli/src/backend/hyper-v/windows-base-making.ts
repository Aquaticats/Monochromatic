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
 How long PowerShell Direct may take, up to a fresh boot, before a create
 refuses. The trial's clone answered after 33.1 seconds.
 */
export const HYPERV_WINDOWS_DIRECT_MILLISECONDS: number = 180_000;

/**
 Seconds the guest may take to shut down cleanly.
 */
const WINDOWS_GUEST_SHUTDOWN_SECONDS = 180;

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
  /**
   Computer name PowerShell Direct answered with.
   */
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
