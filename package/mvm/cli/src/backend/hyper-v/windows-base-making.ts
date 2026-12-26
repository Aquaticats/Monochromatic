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

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  readHostText,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import { runOnHost, } from '../hosts/ssh-command-run.ts';
import { IMAGES, } from '../../registry.ts';
import {
  baseFileNameAtWindows,
  HYPERV_WINDOWS_BASE_FILE_PREFIX,
  HYPERV_WINDOWS_BASE_MACHINE_NAME,
  makeWindowsBasePassword,
  windowsCredentialsPathOf,
  windowsIsoPathOf,
} from './windows-base-facts.ts';
import {
  hostPath,
  makingPathOf,
  parseMakingRecord,
  recordPathOf,
  type FoundBase,
  type HyperVBaseMaking,
  type HyperVBaseRecord,
} from './base-image-facts.ts';
import {
  hashBaseOnHost,
  inspectCandidate,
  isWholeBase,
  listBaseCandidates,
  markReadOnlyOnHost,
} from './base-image-host.ts';
import { runHostPowerShell, } from './operations.ts';
import {
  buildWindowsBaseScript,
  cleanWindowsBaseAttemptScript,
  finishWindowsBaseScript,
  probeWindowsBaseRightsScript,
  shutdownWindowsGuestScript,
  startWindowsBaseMachineScript,
  storeWindowsBaseCredentialsScript,
  type WindowsBaseAttemptPaths,
} from './windows-base-scripts.ts';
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

/**
 Milliseconds the offline build script may take; the evidence page's install
 of the same image took 9 minutes 39 seconds on a slow trial machine.
 */
const WINDOWS_BASE_BUILD_MILLISECONDS = 1_800_000;

//endregion Constants

//region Running a long script

/**
 Runs a PowerShell script file on the host, so a script longer than the
 Windows command line runs whole.

 @param alias - SSH alias of the host

 @param deadlineMs - how long the call may take

 @param path - script file path on the host

 @returns status and both streams

 @example
 ```ts
 const answer = await runHostPowerShellFile({ alias: 'win-host', deadlineMs: 120000, path: 'C:\\b\\build.ps1' });
 ```
 */
async function runHostPowerShellFile({
  alias,
  deadlineMs,
  path,
}: {
  readonly alias: string;
  readonly deadlineMs: number;
  readonly path: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runOnHost({
    alias,
    deadlineMs,
    words: [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-ExecutionPolicy',
      'Bypass',
      '-File',
      path,
    ],
  },);
}

//endregion Running a long script

//region Attempt paths

/**
 Every path one Windows base attempt owns, all under the base folder.

 @param folder - base folder on the host

 @param now - moment the base was made

 @param isoPath - kept evaluation ISO path on the host

 @returns the attempt's paths

 @example
 ```ts
 const attempt = windowsBaseAttemptPaths({ folder: 'C:\\\\b', isoPath: 'C:\\\\b\\\\windows.iso', now: 1 });
 ```
 */
function windowsBaseAttemptPaths({
  folder,
  isoPath,
  now,
}: {
  readonly folder: string;
  readonly isoPath: string;
  readonly now: number;
},): Required<Omit<WindowsBaseAttemptPaths, 'finalPath' | 'recordPath'>> {
  /**
   Work folder holding the disk, mount folders, answer file and machine.
   */
  const workFolder = hostPath({
    parts: [`mvm-windows-work-${String(now,)}`,],
    root: folder,
  },);
  return {
    answerPath: hostPath({
      parts: ['unattend-staged.xml',],
      root: workFolder,
    },),
    diskPath: hostPath({
      parts: ['disk.vhdx',],
      root: workFolder,
    },),
    efiFolder: hostPath({
      parts: ['efi',],
      root: workFolder,
    },),
    isoPath,
    machineFolder: hostPath({
      parts: ['machine',],
      root: workFolder,
    },),
    windowsFolder: hostPath({
      parts: ['windows',],
      root: workFolder,
    },),
    workFolder,
  };
}

/**
 Gives back everything a failed Windows base attempt mounted or created, and
 names what happened when the cleanup itself fails.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - one-line progress sink

 @param paths - paths of the attempt

 */
async function giveBackWindowsAttempt({
  alias,
  folder,
  onLine,
  paths,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
  readonly paths: WindowsBaseAttemptPaths;
},): Promise<void> {
  onLine(`cleaning the Windows base attempt on host ${alias}: about to dismount ${paths.diskPath ?? 'no disk'}, give back the evaluation ISO ${paths.isoPath ?? 'none'}, and delete the work folder ${paths.workFolder ?? 'none'}${paths.finalPath === undefined ? '' : ` and the unfinished base disk ${paths.finalPath}`}`,);
  /**
   Script file on the host that runs the cleanup; removed once it answered.
   */
  const cleanScriptPath = hostPath({
    parts: ['mvm-windows-clean.ps1',],
    root: folder,
  },);
  try {
    await (await import('./create-local-files.ts',)).writeHostBinary({
      alias,
      bytes: new TextEncoder()
        .encode(
          cleanWindowsBaseAttemptScript({
            paths,
            root: folder,
          },),
        ),
      path: cleanScriptPath,
    },);
    /**
     What the cleanup script answered.
     */
    const cleaned = await runHostPowerShellFile({
      alias,
      deadlineMs: 300_000,
      path: cleanScriptPath,
    },);
    if ((cleaned.status !== 0)
      || (!cleaned.stdout.includes('CLEAN_DONE',))) {
      onLine(`cleaning the Windows base attempt on host ${alias} did not finish with status ${String(cleaned.status,)}: ${cleaned.stderr
        .trim()}`,);
    }
  }
  catch (error: unknown) {
    onLine(`cleaning the Windows base attempt on host ${alias} failed: ${caughtValueText(error,)}`,);
  }
  finally {
    try {
      onLine(`about to remove the cleanup script ${cleanScriptPath} on host ${alias}`,);
      await removeHostFile({
        alias,
        os: 'windows',
        path: cleanScriptPath,
      },);
    }
    catch (error: unknown) {
      onLine(`removing the cleanup script ${cleanScriptPath} on host ${alias} failed: ${caughtValueText(error,)}`,);
    }
  }
}

//endregion Attempt paths

//region Clearing a killed maker

/**
 Clears what a Windows base maker that died left, using only the paths its
 making record names: mounted disks and the ISO are given back and the named
 work folder, machine, answer file and unfinished base disk are removed. A base
 whose record is whole is left alone, and no file the record does not name is
 touched.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - one-line progress sink

 @returns whole Windows bases still standing afterwards

 @example
 ```ts
 const whole = await clearWindowsBaseLeftovers({ alias: 'win-host', folder: 'C:\\ProgramData\\mvm\\base', onLine: function say(line) { console.log(line); } });
 ```
 */
export async function clearWindowsBaseLeftovers({
  alias,
  folder,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
},): Promise<readonly FoundBase[]> {
  /**
   Making record text, empty when none stands.
   */
  const makingText = await readHostText({
    alias,
    os: 'windows',
    path: makingPathOf(folder,),
  },);
  if (makingText !== '') {
    /**
     Parsed making record, or its sentinel when damaged.
     */
    const making = parseMakingRecord(makingText,);
    if ((typeof making) === 'symbol') {
      onLine(`clearing a half-made Windows base on host ${alias}: a maker died and left a damaged making record`,);
    }
    else {
      /**
       Path of the base the dead maker named.
       */
      const namedPath = hostPath({
        parts: [making.fileName,],
        root: folder,
      },);
      /**
       Candidate of the named base on the host, whole or not.
       */
      const named = await inspectCandidate({
        alias,
        fileName: making.fileName,
        folder,
      },);
      /**
       Whether the named base stood whole with its record.
       */
      const whole = isWholeBase(named,);
      if (whole) {
        onLine(`kept the whole Windows base ${making.fileName} on host ${alias} while clearing a maker's record`,);
      }
      else {
        onLine(`clearing the half-made Windows base ${making.fileName} on host ${alias}: a maker at ${making.startedAt} died before it finished`,);
      }
      await giveBackWindowsAttempt({
        alias,
        folder,
        onLine,
        paths: {
          ...(making.answerPath === undefined ? {} : { answerPath: making.answerPath, }),
          ...(making.diskPath === undefined ? {} : { diskPath: making.diskPath, }),
          ...(making.efiFolder === undefined ? {} : { efiFolder: making.efiFolder, }),
          ...(whole ? {} : { finalPath: namedPath, recordPath: recordPathOf(namedPath,), }),
          ...(making.isoPath === undefined ? {} : { isoPath: making.isoPath, }),
          ...(making.machineFolder === undefined ? {} : { machineFolder: making.machineFolder, }),
          ...(making.windowsFolder === undefined ? {} : { windowsFolder: making.windowsFolder, }),
          ...(making.workFolder === undefined ? {} : { workFolder: making.workFolder, }),
        },
      },);
    }
    await removeHostFile({
      alias,
      os: 'windows',
      path: makingPathOf(folder,),
    },);
  }
  /**
   Windows base candidates standing after the named cleanup.
   */
  const remaining = await listBaseCandidates({
    alias,
    filePrefix: HYPERV_WINDOWS_BASE_FILE_PREFIX,
    folder,
  },);
  return remaining.filter(function wholeOnly(candidate,) {
    return isWholeBase(candidate,);
  },);
}

//endregion Clearing a killed maker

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
  /**
   Whether the base stood whole with its record before an early end.
   */
  let baseStood = false;
  /**
   Whether the making ended early.
   */
  let failed = false;
  try {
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
    if ((rights.status !== 0)
      || (!rights.stdout.includes('RIGHTS_OK',))) {
      throw new Error(`the Windows base on host ${alias} needs an SSH session that can mount the evaluation ISO and run DISM: status ${String(rights.status,)}: ${rights.stderr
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
    await (await import('./create-local-files.ts',)).writeHostBinary({
      alias,
      bytes: new TextEncoder()
        .encode(
          buildWindowsBaseScript({
            answerPath: paths.answerPath,
            diskPath: paths.diskPath,
            efiFolder: paths.efiFolder,
            isoPath,
            windowsFolder: paths.windowsFolder,
            workFolder: paths.workFolder,
          },),
        ),
      path: buildScriptPath,
    },);
    onLine(`about to mount ${isoPath} read-only, create and mount the dynamic disk ${paths.diskPath}, make its GPT partitions with access paths ${paths.efiFolder} and ${paths.windowsFolder} and no drive letter, and apply image index with DISM and bcdboot on host ${alias}`,);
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
    if ((built.status !== 0)
      || (!built.stdout.includes('BUILD_OK',))) {
      throw new Error(`building the Windows base disk on host ${alias} failed with status ${String(built.status,)}: ${built.stderr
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
    if ((shutdown.status !== 0)
      || (!shutdown.stdout.includes('GUEST_OFF',))) {
      onLine(`the installed guest on host ${alias} did not shut down cleanly within ${String(WINDOWS_GUEST_SHUTDOWN_SECONDS,)} s; the finish step turns the machine off`,);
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
    baseStood = true;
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
  catch (error: unknown) {
    failed = true;
    throw error;
  }
  finally {
    if (failed) {
      await giveBackWindowsAttempt({
        alias,
        folder,
        onLine,
        paths: {
          ...paths,
          ...(baseStood ? {} : { finalPath, recordPath, }),
        },
      },);
    }
  }
}

//endregion Making the base
