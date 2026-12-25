/**
 Reads the cgroup v2 memberships of the workflow step and of a probe transient service, finds the nearest common parent
 of each with the user manager's `app.slice`, and describes the owner of its `cgroup.procs` file.

 Imports only `node:` modules and the step support beside it, because the cargo-shadow suite wrapper runs from source
 with the runner's Node before any workspace dependency is installed.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region Constants

/**
 Path whose line `0::` names this process's cgroup v2 directory.
 */
export const CGROUP_MEMBERSHIP_PATH = '/proc/self/cgroup';

/**
 Mount point of the unified cgroup v2 hierarchy, where the `cgroup.procs` files sit.
 */
export const CGROUP_MOUNT = '/sys/fs/cgroup';

/**
 Prefix of the cgroup v2 membership line in `/proc/self/cgroup`.
 */
export const CGROUP_V2_PREFIX = '0::';

/**
 The user manager slice the cargo-shadow tests place their scopes in.
 */
export const APP_SLICE_NAME = 'system.slice';

/**
 What a cgroup v2 membership reading answered: a path or the absence of a v2 line.
 */
export type CgroupPathReading =
  | { readonly path: string }
    | { readonly absent: true };

//endregion Constants

//region Reading the cgroup proof

/**
 Reads the cgroup v2 path from the `0::<path>` line of `/proc/self/cgroup` text.

 @param text - contents of `/proc/self/cgroup`

 @returns the path, or that the text holds no cgroup v2 line

 @example
 ```ts
 cgroupV2PathOf({ text: '0::/user.slice/app.slice\n' }); // { path: '/user.slice/app.slice' }
 ```
 */
export function cgroupV2PathOf({ text, }: { readonly text: string; },): CgroupPathReading {
  /**
   The cgroup v2 membership line, when there is one.
   */
  const line = text.split('\n',)
    .find(function isV2(entry: string,): boolean {
      return entry.startsWith(CGROUP_V2_PREFIX,);
    },);
  if (line === undefined)
    return { absent: true, };
  /**
   The path after the `0::` prefix.
   */
  const path = line.slice(CGROUP_V2_PREFIX.length,)
    .trim();
  return path === '' ? { absent: true, } : { path, };
}

/**
 Reads this process's cgroup v2 path from `/proc/self/cgroup`, naming a failure on standard error.

 @returns the path, or that the file could not be read or held no v2 line

 @example
 ```ts
 await selfCgroupPath();
 ```
 */
export async function selfCgroupPath(): Promise<CgroupPathReading> {
  try {
    /**
     The membership file's contents.
     */
    const text = await readFile(
      CGROUP_MEMBERSHIP_PATH,
      'utf8',
    );
    return cgroupV2PathOf({ text, },);
  }
  catch (error) {
    sayOnStandardError(`cargo-shadow suite: could not read ${CGROUP_MEMBERSHIP_PATH}: ${String(error,)}`,);
    return { absent: true, };
  }
}

/**
 Finds the nearest common parent of two absolute cgroup paths.

 @param one - one cgroup path

 @param other - another cgroup path

 @returns the longest shared prefix, or `/` when they share no segment

 @example
 ```ts
 commonParentOf({ one: '/system.slice/a', other: '/user.slice/b' }); // '/'
 ```
 */
function commonParentOf({
  one,
  other,
}: {
  readonly one: string;
  readonly other: string;
},): string {
  /**
   Segments of the first path, without empty entries.
   */
  const oneParts = one.split('/',)
    .filter(function notEmpty(part: string,): boolean {
      return part !== '';
    },);
  /**
   Segments of the second path, without empty entries.
   */
  const otherParts = other.split('/',)
    .filter(function notEmpty(part: string,): boolean {
      return part !== '';
    },);
  /**
   Shared leading segments.
   */
  const shared: string[] = [];
  for (const [index, part,] of oneParts.entries()) {
    /**
     Segment at the same position in the other path.
     */
    const otherPart = otherParts[index];
    if ((otherPart === undefined) || (part !== otherPart))
      break;
    shared.push(part,);
  }
  return `/${shared.join('/',)}`;
}

/**
 Describes the owner of one cgroup's `cgroup.procs` file, naming a read failure on standard error.

 @param cgroupPath - path inside the cgroup mount, as `/proc/self/cgroup` prints it

 @returns a phrase naming the uid and gid, or that the owner could not be read

 @example
 ```ts
 await ownerDescriptionOf({ cgroupPath: '/user.slice' });
 ```
 */
async function ownerDescriptionOf({ cgroupPath, }: { readonly cgroupPath: string; },): Promise<string> {
  /**
   Full path of the control group's process list.
   */
  const file = `${CGROUP_MOUNT}${cgroupPath}/cgroup.procs`;
  try {
    /**
     File metadata of the process list.
     */
    const stats = await stat(file,);
    return `owned by uid ${String(stats.uid,)} gid ${String(stats.gid,)}`;
  }
  catch (error) {
    sayOnStandardError(`cargo-shadow suite: could not read the owner of ${file}: ${String(error,)}`,);
    return 'owned by an owner that could not be read';
  }
}

/**
 Prints both `/proc/self/cgroup` memberships and the owner of each common parent's `cgroup.procs`.

 @param stepPath - the workflow step's cgroup path

 @param probePath - the probe transient service's cgroup path

 @example
 ```ts
 await printCgroupProof({ stepPath: '/system.slice/step', probePath: '/user.slice/x/app.slice/p.service' });
 ```
 */
export async function printCgroupProof({
  stepPath,
  probePath,
}: {
  readonly stepPath: string;
  readonly probePath: string;
},): Promise<void> {
  /**
   The user manager's app.slice, which is the parent of the transient service's own group.
   */
  const appSlicePath = dirname(probePath,);
  /**
   The nearest common parent of the workflow step's cgroup and app.slice.
   */
  const stepCommon = commonParentOf({
    one: stepPath,
    other: appSlicePath,
  },);
  /**
   The nearest common parent of the transient service's cgroup and app.slice.
   */
  const probeCommon = commonParentOf({
    one: probePath,
    other: appSlicePath,
  },);
  /**
   Owner of the step's common parent's process list.
   */
  const stepOwner = await ownerDescriptionOf({ cgroupPath: stepCommon, },);
  /**
   Owner of the probe's common parent's process list.
   */
  const probeOwner = await ownerDescriptionOf({ cgroupPath: probeCommon, },);
  say(`cargo-shadow suite: the workflow step's ${CGROUP_MEMBERSHIP_PATH} line is 0::${stepPath}`,);
  say(`cargo-shadow suite: the probe transient service's ${CGROUP_MEMBERSHIP_PATH} line is 0::${probePath}`,);
  say(`cargo-shadow suite: the nearest common parent of the step's cgroup and ${APP_SLICE_NAME} (${appSlicePath}) is ${stepCommon}; its cgroup.procs is ${stepOwner}`,);
  say(`cargo-shadow suite: the nearest common parent of a transient service's cgroup and ${APP_SLICE_NAME} is ${probeCommon}; its cgroup.procs is ${probeOwner}`,);
}

//endregion Reading the cgroup proof
