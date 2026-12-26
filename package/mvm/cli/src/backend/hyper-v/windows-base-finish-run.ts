/**
 Shutting the installed Windows base guest down, finishing its disk, setting
 it read-only, hashing it, keeping its password and writing its record.

 @module
 */

import {
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import type { HyperVBaseRecord, } from './base-image-facts.ts';
import {
  hashBaseOnHost,
  markReadOnlyOnHost,
} from './base-image-host.ts';
import { runHostPowerShell, } from './operations.ts';
import {
  windowsCredentialsPathOf,
} from './windows-base-facts.ts';
import {
  finishWindowsBaseScript,
  parseWindowsBaseReadySize,
  shutdownWindowsGuestScript,
  storeWindowsBaseCredentialsScript,
} from './windows-base-scripts.ts';

//region Constants

/**
 Seconds the guest may take to shut down cleanly.
 */
const WINDOWS_GUEST_SHUTDOWN_SECONDS = 180;

/**
 Milliseconds in one second.
 */
const MS_PER_SECOND = 1_000;

//endregion Constants

//region Finishing the base

/**
 Shuts the installed guest down, finishes the base disk, stores its password,
 sets the disk read-only, hashes it and writes its record.

 @param alias - SSH alias of the host

 @param answerIsoPath - answer ISO path to remove

 @param baseFolder - base folder holding the credentials file

 @param diskPath - installation disk path

 @param fileName - final base disk file name

 @param finalPath - final base disk path

 @param folder - installation attempt folder

 @param machineId - Hyper-V identifier of the temporary install machine

 @param now - moment the base is made

 @param onLine - one-line progress sink

 @param password - base password handed on standard input alone

 @param recordPath - record path on the host

 @param startedAt - moment the base making began

 @returns byte size of the finished base disk

 @example
 ```ts
 await finishWindowsBaseRun({ alias: 'win-host', answerIsoPath: 'C:\\b\\a.iso', diskPath: 'C:\\b\\d.vhdx', fileName: 'w.vhdx', finalPath: 'C:\\b\\w.vhdx', folder: 'C:\\b\\mvm-windows-install', machineId: 'abc', now: Date.now(), onLine: function say() {}, password, recordPath: 'C:\\b\\w.vhdx.json', startedAt: Date.now() });
 ```
 */
export async function finishWindowsBaseRun({
  alias,
  answerIsoPath,
  baseFolder,
  diskPath,
  fileName,
  finalPath,
  folder,
  machineId,
  now,
  onLine,
  password,
  recordPath,
  startedAt,
}: {
  readonly alias: string;
  readonly answerIsoPath: string;
  readonly baseFolder: string;
  readonly diskPath: string;
  readonly fileName: string;
  readonly finalPath: string;
  readonly folder: string;
  readonly machineId: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
  readonly password: string;
  readonly recordPath: string;
  readonly startedAt: number;
},): Promise<number> {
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
    || (!shutdown.stdout
      .includes('GUEST_OFF',))) {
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
      folder,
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
      path: windowsCredentialsPathOf(baseFolder,),
    },),
  },);
  if ((stored.status !== 0)
    || (!stored.stdout
      .includes('CREDENTIALS_STORED',))) {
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
    path: makingPathOfRecord(recordPath,),
  },);
  /**
   Seconds the making took, to one decimal place.
   */
  const seconds = ((Date.now() - startedAt) / MS_PER_SECOND)
    .toFixed(
    1,
    );
  onLine(`made the Windows Hyper-V base ${fileName} on host ${alias} in ${seconds} s`,);
  return size;
}

/**
 Derives the making-record path inside the base folder from a record path.

 @param recordPath - record path beside the base disk

 @returns making record path inside the base folder

 @example
 ```ts
 makingPathOfRecord('C:\\b\\w.vhdx.json'); // 'C:\\b\\making.json'
 ```
 */
function makingPathOfRecord(recordPath: string,): string {
  /**
   Separator the path's own spelling uses.
   */
  const separator = recordPath.includes('/',) ? '/' : '\\';
  /**
   Folder of the record file.
   */
  const folder = recordPath.slice(
    0,
    recordPath.lastIndexOf(separator,),
  );
  return `${folder}${separator}making.json`;
}

//endregion Finishing the base
