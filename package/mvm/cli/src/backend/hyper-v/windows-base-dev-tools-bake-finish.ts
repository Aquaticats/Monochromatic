/**
 Shutting the Windows dev-tools bake guest down cleanly and publishing its disk
 as a whole base only after the guest confirmed the shutdown.

 @module
 */

import { writeHostText, } from '../hosts/host-files.ts';
import {
  hashBaseOnHost,
  markReadOnlyOnHost,
  runPowerShell,
} from './base-image-host.ts';
import { parseWindowsBaseReadySize, } from './windows-base-progress.ts';
import {
  windowsToolsBakeFinishScript,
  windowsToolsShutdownScript,
} from './windows-base-dev-tools-scripts.ts';
import { WINDOWS_TOOLS_SHUTDOWN_SECONDS, } from './windows-base-dev-tools-bake-constants.ts';

//region Steps

/**
 Asks the bake guest to shut itself down and refuses the base when Hyper-V does
 not report the machine off within the wait bound.

 @param alias - SSH alias of the host

 @param credentialsPath - base credentials file path on the host

 @param machineId - Hyper-V identifier of the bake machine

 @throws Error when the guest does not confirm its own shutdown

 @example
 ```ts
 await shutDownWindowsToolsBakeGuest({ alias: 'x13-win', credentialsPath, machineId });
 ```
 */
export async function shutDownWindowsToolsBakeGuest({
  alias,
  credentialsPath,
  machineId,
}: {
  readonly alias: string;
  readonly credentialsPath: string;
  readonly machineId: string;
},): Promise<void> {
  /**
   What shutting the bake guest down answered.
   */
  const shutdown = await runPowerShell({
    alias,
    deadlineMs: 240_000,
    script: windowsToolsShutdownScript({
      credentialsPath,
      machineId,
      waitSeconds: WINDOWS_TOOLS_SHUTDOWN_SECONDS,
    },),
  },);
  if ((shutdown.status !== 0) || (!shutdown.stdout
    .includes('GUEST_OFF',)))
    throw new Error(`the bake guest on host ${alias} did not confirm its own shutdown within ${String(WINDOWS_TOOLS_SHUTDOWN_SECONDS,)} s, so the disk was not switched off and no base is kept from it; its machine and disk are removed and the old bases stay whole`,);
}

/**
 Removes the bake machine, moves the disk to its final base path, marks it
 read-only, hashes it and writes its record.

 @param alias - SSH alias of the host

 @param digest - recipe digest the base carries

 @param diskPath - disk inside the work folder the bake machine ran on

 @param fileName - base file name

 @param finalPath - final base disk path

 @param machineId - Hyper-V identifier of the bake machine

 @param now - moment the base is named for

 @param onLine - one-line progress sink

 @param recordPath - record path beside the final base disk

 @param workFolder - work folder holding the disk and the machine's files

 @throws Error when the finish step fails

 @example
 ```ts
 await finishWindowsToolsBase({ alias: 'x13-win', digest, diskPath, fileName, finalPath, machineId, now: Date.now(), onLine, recordPath, workFolder });
 ```
 */
export async function finishWindowsToolsBase({
  alias,
  digest,
  diskPath,
  fileName,
  finalPath,
  machineId,
  now,
  onLine,
  recordPath,
  workFolder,
}: {
  readonly alias: string;
  readonly digest: string;
  readonly diskPath: string;
  readonly fileName: string;
  readonly finalPath: string;
  readonly machineId: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
  readonly recordPath: string;
  readonly workFolder: string;
},): Promise<void> {
  onLine(`about to remove the bake machine in ${workFolder}, move ${diskPath} to ${finalPath}, and delete the work folder ${workFolder} on host ${alias}`,);
  /**
   What finishing the base disk answered.
   */
  const finished = await runPowerShell({
    alias,
    deadlineMs: 300_000,
    script: windowsToolsBakeFinishScript({
      diskPath,
      finalPath,
      machineId,
      workFolder,
    },),
  },);
  if (finished.status !== 0)
    throw new Error(`finishing the Windows dev-tools base on host ${alias} failed with status ${String(finished.status,)}: ${finished.stdout
      .trim()}`,);
  /**
   Size of the finished base disk on the host.
   */
  const size = parseWindowsBaseReadySize(finished.stdout,);
  onLine(`about to mark ${finalPath} read-only and hash it on host ${alias}`,);
  await markReadOnlyOnHost({
    alias,
    deadlineMs: 120_000,
    file: finalPath,
  },);
  /**
   SHA-256 of the finished base disk on the host.
   */
  const sha256 = await hashBaseOnHost({
    alias,
    deadlineMs: 1_800_000,
    file: finalPath,
  },);
  await writeHostText({
    alias,
    os: 'windows',
    path: recordPath,
    text: JSON.stringify({
      digest,
      fileName,
      madeAt: new Date(now,)
        .toISOString(),
      sha256,
      size,
    },),
  },);
}

//endregion Steps
