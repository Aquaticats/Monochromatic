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

import { readFile, } from 'node:fs/promises';
import { availableParallelism, } from 'node:os';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

//region Cgroup v2 file paths and absence sentinels

/**
 Path of the process's cgroup membership file, whose `0::` line names its
 cgroup v2 directory.
 */
const SELF_CGROUP_PATH = '/proc/self/cgroup';

/**
 Mount root of the cgroup v2 hierarchy.
 */
const CGROUP_MOUNT = '/sys/fs/cgroup';

/**
 Prefix of the cgroup v2 line in `/proc/self/cgroup`.
 */
const CGROUP_V2_LINE_PREFIX = '0::';

/**
 File in each cgroup directory that states its CPU quota and period.
 */
const CPU_MAX_FILE = 'cpu.max';

/**
 Fewest processors a run can start children on.
 */
const MINIMUM_PROCESSORS = 1;

/**
 Result when no cgroup v2 path is stated, so the affinity mask answers.
 */
const ABSENT_CGROUP_PATH: unique symbol = Symbol('processor-allowance/no-cgroup-v2-path',);

/**
 Result when no finite `cpu.max` quota is stated, so the affinity mask answers.
 */
const ABSENT_CPU_QUOTA: unique symbol = Symbol('processor-allowance/no-cpu-max-quota',);

/**
 Result when a cgroup file cannot be read.
 */
const UNREADABLE_CGROUP_FILE: unique symbol = Symbol('processor-allowance/unreadable-cgroup-file',);

//endregion Cgroup v2 file paths and absence sentinels

//region Reading the quota

/**
 Reads one cgroup file, answering a sentinel when it is absent or unreadable.

 @param path - Absolute path of the cgroup file.

 @returns The file text, or {@link UNREADABLE_CGROUP_FILE}.

 @example
 ```ts
 const text = await readCgroupFile({ path: '/proc/self/cgroup' });
 ```
 */
async function readCgroupFile({ path, }: { readonly path: string; },): Promise<string | typeof UNREADABLE_CGROUP_FILE> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,))
      return UNREADABLE_CGROUP_FILE;
    throw error;
  }
}

/**
 Reads the cgroup v2 path this process runs in from `/proc/self/cgroup`.

 A hierarchy that is only cgroup v1 has no `0::` line, so this answers
 {@link ABSENT_CGROUP_PATH} and the caller keeps the affinity mask's answer.

 @param path - File whose `0::` line names the cgroup v2 path.

 @returns The cgroup path, or {@link ABSENT_CGROUP_PATH}.

 @example
 ```ts
 const path = await ownCgroupPath({ path: '/proc/self/cgroup' });
 ```
 */
async function ownCgroupPath({ path, }: { readonly path: string; },): Promise<string | typeof ABSENT_CGROUP_PATH> {
  /**
   Membership text of the process, or the unreadable sentinel.
   */
  const text = await readCgroupFile({ path, },);
  if ((typeof text) === 'symbol')
    return ABSENT_CGROUP_PATH;
  for (const line of text.split(
    '\n',
  )) {
    if (!line.startsWith(
      CGROUP_V2_LINE_PREFIX,
    ))
      continue;
    /**
     Path after the empty controller list and its colon separator.
     */
    const cgroupPath = line.slice(
      CGROUP_V2_LINE_PREFIX.length,
    )
      .trim();
    return cgroupPath === '' ? ABSENT_CGROUP_PATH : cgroupPath;
  }
  return ABSENT_CGROUP_PATH;
}

/**
 Whole processors one cgroup directory's `cpu.max` file states.

 The file holds `quota period` in microseconds; a quota of `max` states no
 limit. A quota below one processor still allows one child at a time, which is
 the fewest a run can start.

 @param directory - Cgroup directory holding `cpu.max`.

 @returns Whole processors, or {@link ABSENT_CPU_QUOTA} when the file is
 absent, malformed, or states `max`.

 @example
 ```ts
 const processors = await processorsStatedBy({ directory: '/sys/fs/cgroup' });
 ```
 */
async function processorsStatedBy({ directory, }: { readonly directory: string; },): Promise<number | typeof ABSENT_CPU_QUOTA> {
  /**
   Text of this directory's `cpu.max`, or the unreadable sentinel.
   */
  const text = await readCgroupFile({
    path: join(
      directory,
      CPU_MAX_FILE,
    ),
  },);
  if ((typeof text) === 'symbol')
    return ABSENT_CPU_QUOTA;
  /**
   Whitespace-separated quota and period fields of the file.
   */
  const [quota, period, ...rest] = text.trim()
    .split(' ',);
  if ((quota === undefined)
    || (quota === 'max')
    || (period === undefined)
    || (rest.length > 0))
    return ABSENT_CPU_QUOTA;
  /**
   Quota in microseconds of processor time per period.
   */
  const quotaMicroseconds = Number(quota,);
  /**
   Period in microseconds the quota is measured over.
   */
  const periodMicroseconds = Number(period,);
  if ((!Number.isFinite(quotaMicroseconds,))
    || (quotaMicroseconds <= 0)
    || (!Number.isFinite(periodMicroseconds,))
    || (periodMicroseconds <= 0))
    return ABSENT_CPU_QUOTA;
  return Math.max(
    MINIMUM_PROCESSORS,
    Math.floor(quotaMicroseconds / periodMicroseconds,),
  );
}

/**
 Smallest quota among one cgroup directory and every parent up to the mount
 root.

 @param directory - Cgroup directory being read.

 @param root - Mount root of the cgroup v2 hierarchy, included in the walk.

 @param smallest - Smallest quota read so far, or {@link ABSENT_CPU_QUOTA}.

 @returns Smallest quota in whole processors, or {@link ABSENT_CPU_QUOTA}.

 @example
 ```ts
 const quota = await smallestQuotaAtOrAbove({
   directory: '/sys/fs/cgroup/a/b',
   root: '/sys/fs/cgroup',
   smallest: ABSENT_CPU_QUOTA,
 });
 ```
 */
async function smallestQuotaAtOrAbove({
  directory,
  root,
  smallest,
}: {
  readonly directory: string;
  readonly root: string;
  readonly smallest: number | typeof ABSENT_CPU_QUOTA;
},): Promise<number | typeof ABSENT_CPU_QUOTA> {
  /**
   Quota this directory's `cpu.max` states.
   */
  const stated = await processorsStatedBy({ directory, },);
  /**
   Smallest quota of this directory and the ancestors read before it.
   */
  const next = (typeof stated) === 'symbol'
    ? smallest
    : ((typeof smallest) === 'symbol') || (stated < smallest)
      ? stated
      : smallest;
  if (directory === root)
    return next;
  /**
   Parent directory above the current one.
   */
  const parent = dirname(directory,);
  if (parent === directory)
    return next;
  return await smallestQuotaAtOrAbove({
    directory: parent,
    root,
    smallest: next,
  },);
}

/**
 Smallest whole-processor quota among a cgroup and every cgroup above it.

 The walk starts at the leaf cgroup and ends at the cgroup mount root,
 including it both. A level whose `cpu.max` is absent, malformed or `max`
 states no limit and the walk goes on.

 @param cgroupDirectory - Leaf cgroup directory this process runs in.

 @param cgroupMount - Mount root of the cgroup v2 hierarchy.

 @returns Smallest quota in whole processors, or {@link ABSENT_CPU_QUOTA}.

 @example
 ```ts
 const quota = await smallestQuotaProcessors({
   cgroupDirectory: '/sys/fs/cgroup/a/b',
   cgroupMount: '/sys/fs/cgroup',
 });
 ```
 */
async function smallestQuotaProcessors({
  cgroupDirectory,
  cgroupMount,
}: {
  readonly cgroupDirectory: string;
  readonly cgroupMount: string;
},): Promise<number | typeof ABSENT_CPU_QUOTA> {
  return await smallestQuotaAtOrAbove({
    directory: resolve(cgroupDirectory,),
    root: resolve(cgroupMount,),
    smallest: ABSENT_CPU_QUOTA,
  },);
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

 @param available - affinity-mask answer to cap and fall back on.

 @param selfCgroupPath - file holding the process's cgroup membership.

 @param cgroupMount - mount root of the cgroup v2 hierarchy.

 @returns Whole processors to start, at least one.

 @example
 ```ts
 const workers = await availableProcessors();
 ```
 */
export async function availableProcessors({
  available = availableParallelism(),
  selfCgroupPath = SELF_CGROUP_PATH,
  cgroupMount = CGROUP_MOUNT,
}: {
  readonly available?: number;
  readonly selfCgroupPath?: string;
  readonly cgroupMount?: string;
} = {},): Promise<number> {
  /**
   Cgroup v2 path of this process, or the absent sentinel.
   */
  const cgroupPath = await ownCgroupPath({ path: selfCgroupPath, },);
  if ((typeof cgroupPath) === 'symbol')
    return available;
  /**
   Smallest quota at or above the process's cgroup, or the absent sentinel.
   */
  const quota = await smallestQuotaProcessors({
    cgroupDirectory: resolve(
      cgroupMount,
      `.${cgroupPath}`,
    ),
    cgroupMount,
  },);
  if ((typeof quota) === 'symbol')
    return available;
  return Math.max(
    MINIMUM_PROCESSORS,
    Math.min(
      available,
      quota,
    ),
  );
}

//endregion Public allowance
