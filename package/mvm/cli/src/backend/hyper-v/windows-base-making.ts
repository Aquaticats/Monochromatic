/**
 Making one Windows base on a Hyper-V host: keeps Microsoft's evaluation ISO
 on the host, checks the SSH session can mount and apply images, builds the
 base disk offline with DISM and bcdboot into folders under mvm's own folder
 with no drive letter, starts a generation 2 machine on that disk alone,
 watches the first start with bounded PowerShell Direct looks and a thumbnail
 picture when a wait lasts too long, shuts the guest down, finishes the base
 disk, hashes it, sets it read-only, writes its record and stores the base
 password. Whatever ends early gives every mount, disk and folder back; a
 making that was killed is cleared by the next one from its making record and
 nothing else.

 @module
 */

import {
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import { IMAGES, } from '../../registry.ts';
import {
  baseFileNameAtWindows,
  HYPERV_WINDOWS_BASE_MACHINE_NAME,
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
  probeWindowsBaseRightsScript,
  storeWindowsBaseCredentialsScript,
} from './windows-base-scripts.ts';
import { buildWindowsBaseScript, } from './windows-base-build-script.ts';
import {
  finishWindowsBaseScript,
  shutdownWindowsGuestScript,
  startWindowsBaseMachineScript,
} from './windows-base-machine-scripts.ts';
import {
  parseWindowsBaseReadySize,
  parseWindowsBuildReport,
  parseWindowsInstallMachineId,
  WINDOWS_INSTALL_MEMORY_GIB,
  WINDOWS_INSTALL_VCPUS,
} from './windows-base-progress.ts';
import { watchWindowsFirstStart, } from './windows-base-first-start-watch.ts';
import { keepWindowsEvaluationIso, } from './windows-base-iso.ts';
import { windowsBaseAnswerFile, } from './windows-base-answer.ts';
import {
  giveBackWindowsAttempt,
  runHostPowerShellFile,
  windowsBaseAttemptPaths,
} from './windows-base-attempt.ts';

//region Constants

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

/**
 Milliseconds the offline build script may take; the evidence page's install
 of the same image took 9 minutes 39 seconds on a slow trial machine.
 */
const WINDOWS_BASE_BUILD_MILLISECONDS = 1_800_000;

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
  if (spec === undefined)
    throw new Error('the image registry has no Windows evaluation image entry',);
  if (spec.osFamily !== 'windows')
    throw new Error('the image registry has no Windows evaluation image entry',);
  /**
   Digest the evaluation image's registry entry records.
   */
  const integrity = spec.integrity;
  if (integrity.algorithm !== 'sha256')
    throw new Error(`the Windows evaluation image uses a digest mvm cannot check: ${integrity.algorithm}`,);
  /**
   Path of the kept evaluation ISO on the host.
   */
  const isoPath = windowsIsoPathOf(folder,);
  /**
   Every path this attempt owns.
   */
  const paths = windowsBaseAttemptPaths({
    folder,
    isoPath,
    now,
  },);
  onLine(`making the Windows Hyper-V base ${fileName} on host ${alias}`,);
  /**
   Whether the base stood whole with its record.
   */
  const standing = { record: false, };
  /**
   Giving back of everything this attempt owns, run when this function leaves
   before the base stood with its record.
   */
  await using givenBack = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (standing.record)
        return;
      await giveBackWindowsAttempt({
        alias,
        folder,
        onLine,
        paths: {
          ...paths,
          finalPath,
          recordPath,
        },
      },);
    },
  };
  /**
   Making record written before any download, mount or build.
   */
  const making: HyperVBaseMaking = {
    fileName,
    startedAt: new Date(startedAt,)
      .toISOString(),
    ...paths,
  };
  await writeHostText({
    alias,
    os: 'windows',
    path: makingPath,
    text: JSON.stringify(making,),
  },);
  await keepWindowsEvaluationIso({
    alias,
    isoPath,
    spec,
  },);
  /**
   Password made for this base, never logged or placed on a command line.
   */
  const password = makeWindowsBasePassword();
  await writeHostText({
    alias,
    os: 'windows',
    path: paths.answerPath,
    text: windowsBaseAnswerFile({
      hostname: WINDOWS_BASE_COMPUTER_NAME,
      password,
    },),
  },);
  onLine(`about to check the SSH session's rights to mount the evaluation ISO ${isoPath} read-only and read its image with DISM on host ${alias}`,);
  /**
   What the rights probe answered.
   */
  const rights = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script: probeWindowsBaseRightsScript({ isoPath, },),
  },);
  if (rights.status !== 0) {
    throw new Error(`the Windows base on host ${alias} needs an SSH session that can mount the evaluation ISO and run DISM: status ${String(rights.status,)}: ${rights.stderr
      .trim()}`,);
  }
  /**
   Standard output the rights probe printed.
   */
  const rightsStdout = rights.stdout;
  if (!rightsStdout.includes('RIGHTS_OK',)) {
    throw new Error(`the Windows base on host ${alias} needs an SSH session that can mount the evaluation ISO and run DISM: ${rights.stderr
      .trim()}`,);
  }
  onLine(`the SSH session on host ${alias} can mount the evaluation ISO and read its image with DISM`,);
  /**
   Build script file inside the work folder, removed with that folder.
   */
  const buildScriptPath = hostPath({
    parts: ['mvm-windows-build.ps1',],
    root: paths.workFolder,
  },);
  /**
   Build script bytes uploaded to the host.
   */
  const buildScriptBytes = new TextEncoder()
    .encode(
    buildWindowsBaseScript({
      answerPath: paths.answerPath,
      diskPath: paths.diskPath,
      efiFolder: paths.efiFolder,
      isoPath,
      windowsFolder: paths.windowsFolder,
      workFolder: paths.workFolder,
    },),
    );
  await (await import('./create-local-files.ts',)).writeHostBinary({
    alias,
    bytes: buildScriptBytes,
    path: buildScriptPath,
  },);
  onLine(`about to mount ${isoPath} read-only, create and mount the dynamic disk ${paths.diskPath}, make its GPT partitions with access paths ${paths.efiFolder} and ${paths.windowsFolder} and no drive letter, and apply image with DISM and bcdboot on host ${alias}`,);
  /**
   What the offline build script answered.
   */
  const built = await runHostPowerShellFile({
    alias,
    deadlineMs: WINDOWS_BASE_BUILD_MILLISECONDS,
    path: buildScriptPath,
  },);
  /**
   Free space and step timings the build script printed.
   */
  const report = parseWindowsBuildReport(built.stdout,);
  if (report.freeGib !== undefined)
    onLine(`host ${alias} had ${String(report.freeGib,)} GB free on C: before the Windows base build`,);
  for (const step of report.steps) {
    onLine(`the Windows base build step ${step.name} took ${String(step.seconds,)} s on host ${alias}`,);
  }
  if (built.status !== 0) {
    throw new Error(`building the Windows base disk on host ${alias} failed with status ${String(built.status,)}: ${built.stderr
      .trim()}`,);
  }
  /**
   Standard output the build script printed.
   */
  const builtStdout = built.stdout;
  if (!builtStdout.includes('BUILD_OK',)) {
    throw new Error(`building the Windows base disk on host ${alias} printed no BUILD_OK: ${built.stderr
      .trim()}`,);
  }
  onLine(`about to start a generation 2 machine on ${paths.diskPath} with no disc drive on host ${alias}`,);
  /**
   What the machine script answered.
   */
  const started = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script: startWindowsBaseMachineScript({
      diskPath: paths.diskPath,
      folder: paths.machineFolder,
      machineName: HYPERV_WINDOWS_BASE_MACHINE_NAME,
      memoryGiB: WINDOWS_INSTALL_MEMORY_GIB,
      vcpus: WINDOWS_INSTALL_VCPUS,
    },),
  },);
  if (started.status !== 0) {
    throw new Error(`starting the Windows base machine on host ${alias} failed with status ${String(started.status,)}: ${started.stderr
      .trim()}`,);
  }
  /**
   Hyper-V identifier of the machine running the first start.
   */
  const machineId = parseWindowsInstallMachineId(started.stdout,);
  onLine(`the Windows base machine ${machineId} runs the first start on host ${alias}`,);
  /**
   Path of the wait script, inside the work folder so cleanup removes it.
   */
  const waitScriptPath = hostPath({
    parts: [`mvm-windows-wait-${String(now,)}.ps1`,],
    root: paths.workFolder,
  },);
  await watchWindowsFirstStart({
    alias,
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
  if (shutdown.status !== 0) {
    onLine(`the installed guest on host ${alias} did not shut down cleanly within ${String(WINDOWS_GUEST_SHUTDOWN_SECONDS,)} s; the finish step turns the machine off`,);
  }
  /**
   Standard output the shutdown script printed.
   */
  const shutdownStdout = shutdown.stdout;
  if (!shutdownStdout.includes('GUEST_OFF',)) {
    onLine(`the installed guest on host ${alias} did not confirm its stop within ${String(WINDOWS_GUEST_SHUTDOWN_SECONDS,)} s; the finish step turns the machine off`,);
  }
  onLine(`about to remove the temporary machine in ${paths.machineFolder}, move ${paths.diskPath} to ${finalPath}, and delete the work folder ${paths.workFolder} on host ${alias}`,);
  /**
   What finishing the base disk answered.
   */
  const finished = await runHostPowerShell({
    alias,
    deadlineMs: 300_000,
    script: finishWindowsBaseScript({
      diskPath: paths.diskPath,
      finalPath,
      machineFolder: paths.machineFolder,
      workFolder: paths.workFolder,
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
  if (stored.status !== 0) {
    throw new Error(`keeping the Windows base password on host ${alias} failed with status ${String(stored.status,)}: ${stored.stderr
      .trim()}`,);
  }
  /**
   Standard output the credentials script printed.
   */
  const storedStdout = stored.stdout;
  if (!storedStdout.includes('CREDENTIALS_STORED',)) {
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
  standing.record = true;
  onLine(`about to remove the making record ${makingPath} on host ${alias}`,);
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
