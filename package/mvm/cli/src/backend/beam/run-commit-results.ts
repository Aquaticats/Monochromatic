/**
 Bringing named files back from a `run-commit` machine.

 The guest copies each named file into the results folder on the run's Beam
 volume before the machine is destroyed; the host then copies each file out of
 the volume. The volume's multipart copy is the binary transport, so a result
 file is not held in memory or carried as base64 through an exec command.

 @module
 */

import { basename, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { copyFileFromBeamVolume, } from './run-commit-volume.ts';

//region Shapes

/**
 One named result file and the host path it is copied to.
 */
export type RunCommitResultTarget = {
  /**
   The path as the caller named it inside the guest.
   */
  readonly guestPath: string;
  /**
   The file name the host copy is written to under the caller's working folder.
   */
  readonly hostPath: string;
};

/**
 Sentinel saying one result file was copied out.
 */
const COPIED = Symbol('result file copied',);

/**
 A result file the host could not copy out.
 */
export type RunCommitResultFailure = {
  /**
   The path as the caller named it.
   */
  readonly guestPath: string;
  /**
   What the copy reported, masked.
   */
  readonly reason: string;
};

//endregion Shapes

//region Targets

/**
 Maps each guest result path to the host file name its copy is written to.

 @param guestPaths - paths the caller named after `--pull`

 @returns each guest path with its host file name

 @throws Error when a path names a folder or has no usable file name

 @example
 ```ts
 resultTargetsOf(['/root/log.txt']); // [{ guestPath: '/root/log.txt', hostPath: 'log.txt' }]
 ```
 */
export function resultTargetsOf(guestPaths: readonly string[],): readonly RunCommitResultTarget[] {
  return guestPaths.map(function targetOf(guestPath: string,): RunCommitResultTarget {
    if ((guestPath.length === 0) || guestPath.endsWith('/',))
      throw new Error(`run-commit --pull needs a file path, and '${guestPath}' names no file`,);
    /**
     The host file name of the guest path.
     */
    const hostPath = basename(guestPath,);
    if (
      (hostPath === '')
        || (hostPath === '.')
        || (hostPath === '..')
    )
      throw new Error(`run-commit --pull needs a file path, and '${guestPath}' names no file`,);
    return {
      guestPath,
      hostPath,
    };
  },);
}

//endregion Targets

//region Copy

/**
 Copies every named result file out of the run's volume into the caller's
 working folder, answering the files that could not be copied.

 @param targets - guest paths and their host file names

 @param volumeName - volume the guest staged the files on

 @returns one failure per file that could not be copied, in the order named

 @example
 ```ts
 const failures = await bringBackRunCommitResults({ targets, volumeName: 'qk-0123456789ab' });
 ```
 */
export async function bringBackRunCommitResults({
  targets,
  volumeName,
}: {
  readonly targets: readonly RunCommitResultTarget[];
  readonly volumeName: string;
},): Promise<readonly RunCommitResultFailure[]> {
  /**
   Each copy's answer, successful or failed, in the caller's order.
   */
  const settled = await Promise.all(targets.map(async function copyOne(
    target: RunCommitResultTarget,
    index: number,
  ): Promise<RunCommitResultFailure | typeof COPIED> {
    try {
      await copyFileFromBeamVolume({
        hostPath: target.hostPath,
        volumeName,
        volumePath: `.mvm/results/${String(index,)}`,
      },);
      return COPIED;
    }
    catch (error: unknown) {
      return {
        guestPath: target.guestPath,
        reason: caughtValueText(error,),
      };
    }
  },),);
  /**
   Only the failed copies.
   */
  const failures: RunCommitResultFailure[] = [];
  for (const failure of settled) {
    if (failure !== COPIED)
      failures.push(failure,);
  }
  return failures;
}

//endregion Copy
