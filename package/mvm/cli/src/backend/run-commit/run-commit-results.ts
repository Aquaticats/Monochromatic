/**
 Bringing named files back from a `run-commit` machine.

 The host pulls each named file out of the still-running machine through the
 chosen provider port before the machine is destroyed, and writes it under the
 caller's working folder beside the command's own output.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { basename, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { RUN_COMMIT_REPOSITORY_DIR, } from './commit-checkout.ts';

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
const COPIED = Symbol('COPIED: result file was copied to the host',);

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
 Last path part of a guest path in the named style, without either separator.

 @param guestPath - guest path to take the last part of

 @param style - path style the guest uses

 @returns last path part

 @example
 ```ts
 guestBasenameOf(String.raw`C:\Temp\out.txt`, 'windows'); // 'out.txt'
 ```
 */
function guestBasenameOf({
  guestPath,
  style,
}: {
  readonly guestPath: string;
  readonly style: 'posix' | 'windows';
},): string {
  if (style === 'posix')
    return basename(guestPath,);
  return guestPath
    .split('\\')
    .join('/')
    .split('/')
    .filter(function notEmpty(part: string,): boolean {
      return part !== '';
    },)
    .at(-1,)
    ?? '';
}

/**
 Maps each guest result path to the host file name its copy is written to in
 the guest path style named.

 @param guestPaths - paths the caller named after `--pull`

 @param style - path style the guest uses, posix when omitted

 @returns each guest path with its host file name

 @throws Error when a path names a folder or has no usable file name

 @example
 ```ts
 resultTargetsForOs({ guestPaths: ['C:\\Temp\\out.txt'], style: 'windows' });
 ```
 */
export function resultTargetsForOs({
  guestPaths,
  style = 'posix',
}: {
  readonly guestPaths: readonly string[];
  readonly style?: 'posix' | 'windows';
},): readonly RunCommitResultTarget[] {
  return guestPaths.map(function targetOf(guestPath: string,): RunCommitResultTarget {
    if ((guestPath.length === 0)
      || guestPath.endsWith('/',)
      || ((style === 'windows') && guestPath.endsWith('\\')))
      throw new Error(`run-commit --pull needs a file path, and '${guestPath}' names no file`,);
    /**
     The host file name of the guest path.
     */
    const hostPath = guestBasenameOf({
      guestPath,
      style,
    },);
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

/**
 Maps each guest result path to the host file name its copy is written to in
 the POSIX guest path style.

 @param guestPaths - paths the caller named after `--pull`

 @returns each guest path with its host file name

 @throws Error when a path names a folder or has no usable file name

 @example
 ```ts
 resultTargetsOf(['/root/log.txt']); // [{ guestPath: '/root/log.txt', hostPath: 'log.txt' }]
 ```
 */
export function resultTargetsOf(guestPaths: readonly string[],): readonly RunCommitResultTarget[] {
  return resultTargetsForOs({
    guestPaths,
    style: 'posix',
  },);
}

/**
 The absolute guest path one named result file has inside the checkout.

 @param guestPath - path the caller named, relative to the checkout unless absolute

 @returns the absolute guest path

 @example
 ```ts
 resolvedGuestPathOf({ guestPath: 'logs/out.txt', repositoryDir: '/root/work', style: 'posix' }); // '/root/work/logs/out.txt'
 ```
 */
export function resolvedGuestPathOf({
  guestPath,
  repositoryDir,
  style,
}: {
  readonly guestPath: string;
  readonly repositoryDir: string;
  readonly style: 'posix' | 'windows';
},): string {
  if (style === 'posix') {
    return guestPath.startsWith('/',)
      ? guestPath
      : `${repositoryDir}/${guestPath}`;
  }
  /**
   Whether the guest path names an absolute Windows path.
   */
  const absolute = guestPath.startsWith('\\',)
    || ((guestPath.length > 2)
      && (guestPath.charAt(1,) === ':')
      && ((guestPath.charAt(2,) === '\\') || (guestPath.charAt(2,) === '/')));
  if (absolute)
    return guestPath;
  return `${repositoryDir}\\${guestPath.replaceAll(
    '/',
    '\\',
  )}`;
}

//endregion Targets

//region Copy

/**
 Copies every named result file out of the machine into the caller's working
 folder, answering the files that could not be copied.

 @param pullFile - chosen provider port's file pull

 @param targets - guest paths and their host file names

 @param machineName - ephemeral machine name without mvm's prefix

 @returns one failure per file that could not be copied, in the order named

 @example
 ```ts
 const failures = await bringBackRunCommitResults({ machineName: 'wt-e1a2b3c4', pullFile, targets });
 ```
 */
export async function bringBackRunCommitResults({
  guestCheckoutDir = RUN_COMMIT_REPOSITORY_DIR,
  guestPathStyle = 'posix',
  machineName,
  pullFile,
  targets,
}: {
  readonly guestCheckoutDir?: string;
  readonly guestPathStyle?: 'posix' | 'windows';
  readonly machineName: string;
  readonly pullFile: (input: {
    readonly name: string;
    readonly guestPath: string;
  },) => Promise<Buffer>;
  readonly targets: readonly RunCommitResultTarget[];
},): Promise<readonly RunCommitResultFailure[]> {
  /**
   Each copy's answer, successful or failed, in the caller's order.
   */
  const settled = await Promise.all(targets.map(async function copyOne(
    target: RunCommitResultTarget,
  ): Promise<RunCommitResultFailure | typeof COPIED> {
    try {
      /**
       File bytes pulled out of the guest.
       */
      const bytes = await pullFile({
        guestPath: resolvedGuestPathOf({
          guestPath: target.guestPath,
          repositoryDir: guestCheckoutDir,
          style: guestPathStyle,
        },),
        name: machineName,
      },);
      await writeFile(
        target.hostPath,
        bytes,
      );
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
