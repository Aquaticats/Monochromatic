/**
 One Windows base attempt's own paths and the giving back of everything an
 early end or a killed maker left mounted or created.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { removeHostFile, } from '../hosts/host-files.ts';
import {
  IMAGES,
  type WindowsImageSpec,
} from '../../registry.ts';
import { runOnHost, } from '../hosts/ssh-command-run.ts';
import { hostPath, } from './base-image-facts.ts';
import {
  cleanWindowsBaseAttemptScript,
  type WindowsBaseAttemptPaths,
} from './windows-base-clean-script.ts';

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
export async function runHostPowerShellFile({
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

 @param isoPath - kept evaluation ISO path on the host

 @param now - moment the base was made

 @returns the attempt's paths

 @example
 ```ts
 const attempt = windowsBaseAttemptPaths({ folder: 'C:\\\\b', isoPath: 'C:\\\\b\\\\windows.iso', now: 1 });
 ```
 */
export function windowsBaseAttemptPaths({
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

//endregion Attempt paths

//region Giving an attempt back

/**
 Gives back everything a failed Windows base attempt mounted or created, and
 names what happened when the cleanup itself fails.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - one-line progress sink

 @param paths - paths of the attempt

 @example
 ```ts
 await giveBackWindowsAttempt({ alias: 'win-host', folder: 'C:\\b', onLine, paths: { workFolder: 'C:\\b\\mvm-windows-work-1' } });
 ```
 */
export async function giveBackWindowsAttempt({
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
  /**
   Removal of the cleanup script, run when this function leaves.
   */
  await using removedCleanupScript = {
    async [Symbol.asyncDispose](): Promise<void> {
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
    },
  };
  try {
    /**
     Cleanup script bytes uploaded to the host.
     */
    const cleanScriptBytes = new TextEncoder()
      .encode(
      cleanWindowsBaseAttemptScript({
        paths,
        root: folder,
      },),
      );
    await (await import('./create-local-files.ts',)).writeHostBinary({
      alias,
      bytes: cleanScriptBytes,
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
    /**
     Standard output the cleanup script printed.
     */
    const cleanedStdout = cleaned.stdout;
    if ((cleaned.status !== 0)
      || (!cleanedStdout.includes('CLEAN_DONE',))) {
      onLine(`cleaning the Windows base attempt on host ${alias} did not finish with status ${String(cleaned.status,)}: ${cleaned.stderr
        .trim()}`,);
    }
  }
  catch (error: unknown) {
    onLine(`cleaning the Windows base attempt on host ${alias} failed: ${caughtValueText(error,)}`,);
  }
}

//endregion Giving an attempt back

//region Evaluation image

/**
 Reads the Windows evaluation image entry from the registry and refuses one
 mvm cannot verify.

 @returns the Windows evaluation image entry

 @example
 ```ts
 const spec = windowsEvaluationImageSpec();
 ```
 */
export function windowsEvaluationImageSpec(): WindowsImageSpec {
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
  const { integrity, } = spec;
  if (integrity.algorithm !== 'sha256')
    throw new Error(`the Windows evaluation image uses a digest mvm cannot check: ${integrity.algorithm}`,);
  return spec;
}

//endregion Evaluation image
