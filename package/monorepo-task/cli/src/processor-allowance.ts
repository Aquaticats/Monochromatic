/**
 How many processors this process may use, and so how many children a task may
 start beside each other.

 Node's `availableParallelism()` follows the CPU affinity mask and, on the
 Linux kernel probed for issue 6720, ignores the cgroup v2 `cpu.max` quota:
 inside a `systemd-run` scope of `CPUQuota=400%` it answers 32 where `nproc`
 answers 4. The quota is read from `cpu.max` in the process's own cgroup and
 every cgroup above it; the smallest finite quota wins, a `max` line states no
 limit, and a system with no cgroup v2 hierarchy keeps
 `availableParallelism()` as it was.

 @module
 */

import { readFileSync, } from 'node:fs';
import { availableParallelism, } from 'node:os';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

//region Cgroup v2 file paths

/**
 Path of the process's cgroup membership file, whose `0::` line names its
 cgroup v2 directory.
 */
const SELF_CGROUP_PATH = '/proc/self/cgroup';

/**
 Mount root of the cgroup v2 hierarchy.
 */
const CGROUP_MOUNT = '/sys/fs/cgroup';

//endregion Cgroup v2 file paths

//region Reading the quota

/**
 Reads the cgroup v2 path this process runs in from `/proc/self/cgroup`.

 A hierarchy that is only cgroup v1 has no `0::` line, so this answers
 undefined and the caller keeps the affinity mask's answer.

 @param path - File whose `0::` line names the cgroup v2 path.

 @returns The cgroup path, or undefined when no cgroup v2 line is readable.

 @example
 ```ts
 const path = ownCgroupPath({ path: '/proc/self/cgroup' });
 ```
 */
function ownCgroupPath({ path, }: { readonly path: string; },): string | undefined {
  let text: string;
  try {
    text = readFileSync(
      path,
      'utf8',
    );
  }
  catch {
    return undefined;
  }
  for (const line of text.split('\n',)) {
    if (line.startsWith('0::',)) {
      /**
       The path starts after the empty controller list and its colon separator.
       */
      const cgroupPath = line.slice(3,)
        .trim();
      return cgroupPath === '' ? undefined : cgroupPath;
    }
  }
  return undefined;
}

/**
 Whole processors one cgroup directory's `cpu.max` file states.

 The file holds `quota period` in microseconds; a quota of `max` states no
 limit. A quota below one processor still allows one child at a time, which is
 the fewest a run can start.

 @param directory - Cgroup directory holding `cpu.max`.

 @returns Whole processors, or undefined when the file is absent, malformed,
 or states `max`.

 @example
 ```ts
 const processors = processorsStatedBy({ directory: '/sys/fs/cgroup' });
 ```
 */
function processorsStatedBy({ directory, }: { readonly directory: string; },): number | undefined {
  let text: string;
  try {
    text = readFileSync(
      join(
        directory,
        'cpu.max',
      ),
      'utf8',
    );
  }
  catch {
    return undefined;
  }
  const [quota, period, ...rest] = text.trim()
    .split(/\s+/u,);
  if ((quota === undefined) || (quota === 'max') || (period === undefined) || (rest.length > 0))
    return undefined;
  const quotaMicroseconds = Number(quota,);
  const periodMicroseconds = Number(period,);
  if ((!Number.isFinite(quotaMicroseconds,)) || (quotaMicroseconds <= 0)
    || (!Number.isFinite(periodMicroseconds,)) || (periodMicroseconds <= 0))
    return undefined;
  return Math.max(
    1,
    Math.floor(quotaMicroseconds / periodMicroseconds,),
  );
}

/**
 Smallest whole-processor quota among a cgroup and every cgroup above it.

 The walk starts at the leaf cgroup and ends at the cgroup mount root,
 including it both. A level whose `cpu.max` is absent, malformed or `max`
 states no limit and the walk goes on.

 @param cgroupDirectory - Leaf cgroup directory this process runs in.

 @param cgroupMount - Mount root of the cgroup v2 hierarchy.

 @returns Smallest quota in whole processors, or undefined when no level states
 one.

 @example
 ```ts
 const quota = smallestQuotaProcessors({
   cgroupDirectory: '/sys/fs/cgroup/a/b',
   cgroupMount: '/sys/fs/cgroup',
 });
 ```
 */
function smallestQuotaProcessors({
  cgroupDirectory,
  cgroupMount,
}: {
  readonly cgroupDirectory: string;
  readonly cgroupMount: string;
},): number | undefined {
  /**
   Mount root stops the upward walk after it has been read.
   */
  const root = resolve(cgroupMount,);
  let smallest: number | undefined;
  for (let directory = resolve(cgroupDirectory,); ; directory = dirname(directory,)) {
    const stated = processorsStatedBy({ directory, },);
    if ((stated !== undefined) && ((smallest === undefined) || (stated < smallest)))
      smallest = stated;
    if (directory === root)
      break;
    const parent = dirname(directory,);
    if (parent === directory)
      break;
  }
  return smallest;
}

//endregion Reading the quota

//region Public allowance

/**
 Processors this process may use, from the cgroup v2 quota and the affinity
 mask.

 Reads the smallest finite `cpu.max` quota of the process's own cgroup and
 every cgroup above it, then caps it at `availableParallelism()`, which
 follows the CPU affinity mask. A `max` line states no quota and the walk goes
 on; a system with no cgroup v2 hierarchy, or an unreadable one, keeps the
 mask's answer.

 @param options - test seams for the cgroup files and the affinity-mask fallback.

 @returns Whole processors to start, at least one.

 @example
 ```ts
 const workers = availableProcessors();
 ```
 */
export function availableProcessors({
  available = availableParallelism(),
  selfCgroupPath = SELF_CGROUP_PATH,
  cgroupMount = CGROUP_MOUNT,
}: {
  readonly available?: number;
  readonly selfCgroupPath?: string;
  readonly cgroupMount?: string;
} = {},): number {
  const cgroupPath = ownCgroupPath({ path: selfCgroupPath, },);
  if (cgroupPath === undefined)
    return available;
  const quota = smallestQuotaProcessors({
    cgroupDirectory: resolve(
      cgroupMount,
      `.${cgroupPath}`,
    ),
    cgroupMount,
  },);
  if (quota === undefined)
    return available;
  return Math.max(
    1,
    Math.min(
      available,
      quota,
    ),
  );
}

//endregion Public allowance
