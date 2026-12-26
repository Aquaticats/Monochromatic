/**
 How many bytes this process can still take before a memory limit is met, and
 how many processors its control group quota allows.

 The memory reading walks cgroup v2 directories from the process's own up to
 the mount root and takes the least room left by any of them: `memory.max` and
 `memory.high`, where set, less `memory.current`, with `inactive_file` of
 `memory.stat` counted as free because the kernel can give that file cache back.
 `MemAvailable` of `/proc/meminfo` caps the same answer, so no control group,
 an unreadable file or a system other than Linux gives the computer's own
 answer.

 @module
 */

import { availableParallelism, } from 'node:os';

import {
  cgroupDirectoriesOf,
  cgroupHeadroomBytesAt,
  cgroupV2PathFrom,
  NO_CPU_QUOTA,
  processorsStatedBy,
  readIfReadable,
  UNREADABLE_CGROUP,
} from './cgroup-limit-files.ts';
import {
  NOT_A_NUMBER,
  parseNumber,
  type LocalResourceSources,
} from './reading-types.ts';

//region Paths and constants

/**
 Path of the process's cgroup membership file, whose `0::` line names its
 cgroup v2 directory.
 */
const SELF_CGROUP_PATH = '/proc/self/cgroup';

/**
 Path of the computer's memory information.
 */
const MEMINFO_PATH = '/proc/meminfo';

/**
 Bytes in one kibibyte, the unit `/proc/meminfo` states.
 */
const KIBIBYTE_BYTES = 1_024;

/**
 Fewest processors a run can start children on.
 */
const MINIMUM_PROCESSORS = 1;

/**
 Word before the available memory value in `/proc/meminfo`.
 */
const MEM_AVAILABLE_KEY = 'MemAvailable';

//endregion Paths and constants

//region Reading the computer's memory file

/**
 Reads one field's first number from `/proc/meminfo` text.

 @param text - text of `/proc/meminfo`

 @param key - field name before the colon

 @returns number in the file's unit, or {@link NOT_A_NUMBER} when absent or
 unparseable
 */
function meminfoValue({
  text,
  key,
}: {
  readonly text: string;
  readonly key: string;
},): number | typeof NOT_A_NUMBER {
  for (const line of text.split('\n',)) {
    /**
     Colon separating field name from value.
     */
    const colon = line.indexOf(':',);
    if (colon === (-1))
      continue;
    /**
     Field name before the colon, trimmed.
     */
    const name = line.slice(
      0,
      colon,
    )
      .trim();
    if (name !== key)
      continue;
    /**
     First word of the value, which is its number.
     */
    const first = line.slice(colon + 1,)
      .trim()
      .split(' ',)[0]
      ?? '';
    return parseNumber(first,);
  }
  return NOT_A_NUMBER;
}

//endregion Reading the computer's memory file

//region Public readings

/**
 Bytes this process can still take before a memory limit is met.

 The least of what each cgroup from this process's own up to the mount root
 leaves, and of `MemAvailable` of the computer. A cgroup leaves its smallest
 finite `memory.max` and `memory.high` less `memory.current`, plus the
 `inactive_file` cache in `memory.stat`, never below zero. No cgroup v2 path,
 an unreadable cgroup file or a system other than Linux answers the computer's
 own `MemAvailable`.

 @param sources - caller's sources for the files of this computer

 @returns bytes that may still be taken, or zero when even `/proc/meminfo`
 could not be read

 @example
 ```ts
 const bytes = await memoryHeadroomBytes(sources);
 ```
 */
export async function memoryHeadroomBytes(sources: LocalResourceSources,): Promise<number> {
  /**
   Text of `/proc/meminfo`, or the unreadable sentinel.
   */
  const meminfoText = await readIfReadable({
    path: MEMINFO_PATH,
    readText: sources.readText,
  },);
  if ((typeof meminfoText) === 'symbol')
    return 0;
  /**
   Available memory in the file's kibibytes, or the not-a-number sentinel.
   */
  const availableKib = meminfoValue({
    key: MEM_AVAILABLE_KEY,
    text: meminfoText,
  },);
  if ((typeof availableKib) === 'symbol')
    return 0;
  /**
   Computer's own available bytes, the answer of every fallback.
   */
  const computerAvailable = availableKib * KIBIBYTE_BYTES;
  if ((sources.platform ?? process.platform) !== 'linux')
    return computerAvailable;
  /**
   Text of the process's cgroup membership, or the unreadable sentinel.
   */
  const selfCgroupText = await readIfReadable({
    path: SELF_CGROUP_PATH,
    readText: sources.readText,
  },);
  if ((typeof selfCgroupText) === 'symbol')
    return computerAvailable;
  /**
   Process's cgroup v2 path, or the absent sentinel.
   */
  const cgroupPath = cgroupV2PathFrom({ text: selfCgroupText, },);
  if ((typeof cgroupPath) === 'symbol')
    return computerAvailable;
  /**
   Room left by every cgroup directory from this one up to the root.
   */
  const lefts = await Promise.all(
    cgroupDirectoriesOf({ cgroupPath, },)
      .map(async function roomAt(directory,): Promise<number | typeof UNREADABLE_CGROUP> {
        return await cgroupHeadroomBytesAt({
          directory,
          readText: sources.readText,
        },);
      },),
  );
  if (lefts.some(function unreadable(value,) {
    return (typeof value) === 'symbol';
  },))
    return computerAvailable;
  /**
   Numeric room values, which the check above leaves as numbers only.
   */
  const rooms = lefts.filter(function isRoom(value,): value is number {
    return (typeof value) === 'number';
  },);
  return Math.min(
    computerAvailable,
    ...rooms,
  );
}

/**
 Processors this process may start children on, from the cgroup v2 quota and
 the affinity mask.

 Reads the smallest finite `cpu.max` quota of the process's own cgroup and
 every cgroup above it, then caps it at `availableParallelism()`, which
 follows the CPU affinity mask. A `max` line states no quota and the walk goes
 on; no cgroup v2 hierarchy, an unreadable one or a system other than Linux
 keeps the mask's answer.

 @param sources - caller's sources for the files of this computer

 @param available - affinity-mask answer to cap and fall back on

 @returns whole processors to start, at least one

 @example
 ```ts
 const workers = await availableProcessors({ sources });
 ```
 */
export async function availableProcessors({
  sources,
  available = availableParallelism(),
}: {
  readonly sources: LocalResourceSources;
  readonly available?: number;
},): Promise<number> {
  if ((sources.platform ?? process.platform) !== 'linux')
    return available;
  /**
   Text of the process's cgroup membership, or the unreadable sentinel.
   */
  const selfCgroupText = await readIfReadable({
    path: SELF_CGROUP_PATH,
    readText: sources.readText,
  },);
  if ((typeof selfCgroupText) === 'symbol')
    return available;
  /**
   Process's cgroup v2 path, or the absent sentinel.
   */
  const cgroupPath = cgroupV2PathFrom({ text: selfCgroupText, },);
  if ((typeof cgroupPath) === 'symbol')
    return available;
  /**
   Quotas stated by every cgroup directory from this one up to the root.
   */
  const quotas = await Promise.all(
    cgroupDirectoriesOf({ cgroupPath, },)
      .map(async function quotaAt(directory,): Promise<number | typeof NO_CPU_QUOTA> {
        return await processorsStatedBy({
          directory,
          readText: sources.readText,
        },);
      },),
  );
  /**
   Finite quotas read from those directories.
   */
  const finite = quotas.filter(function isQuota(value,): value is number {
    return (typeof value) === 'number';
  },);
  if (finite.length === 0)
    return available;
  /**
   Smallest finite quota among them.
   */
  const smallest = Math.min(...finite,);
  return Math.max(
    MINIMUM_PROCESSORS,
    Math.min(
      available,
      smallest,
    ),
  );
}

//endregion Public readings
