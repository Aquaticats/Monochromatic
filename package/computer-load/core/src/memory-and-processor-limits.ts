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
import { resolve, } from 'node:path';

import {
  NOT_A_NUMBER,
  parseNumber,
  type LocalResourceSources,
} from './reading-types.ts';

//region Paths, constants and absence sentinels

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
 File stating a cgroup's hard memory limit, in bytes or `max`.
 */
const MEMORY_MAX_FILE = 'memory.max';

/**
 File stating a cgroup's soft memory limit, in bytes or `max`.
 */
const MEMORY_HIGH_FILE = 'memory.high';

/**
 File stating a cgroup's current memory use, in bytes.
 */
const MEMORY_CURRENT_FILE = 'memory.current';

/**
 File holding a cgroup's memory counters, including reclaimable file cache.
 */
const MEMORY_STAT_FILE = 'memory.stat';

/**
 File stating a cgroup's CPU quota and period.
 */
const CPU_MAX_FILE = 'cpu.max';

/**
 Word that states no limit in a cgroup limit file.
 */
const NO_LIMIT_WORD = 'max';

/**
 Key of reclaimable file cache in `memory.stat`.
 */
const INACTIVE_FILE_KEY = 'inactive_file';

/**
 Word before the available memory value in `/proc/meminfo`.
 */
const MEM_AVAILABLE_KEY = 'MemAvailable';

/**
 Returned by a read that answered no text because the file is absent or could
 not be read.
 */
const UNREADABLE_FILE: unique symbol = Symbol('memory-and-processor-limits/unreadable-file',);

/**
 Returned when `/proc/self/cgroup` states no cgroup v2 path.
 */
const NO_CGROUP_PATH: unique symbol = Symbol('memory-and-processor-limits/no-cgroup-v2-path',);

/**
 Returned when a memory limit file states `max` or no finite limit.
 */
const NO_FINITE_LIMIT: unique symbol = Symbol('memory-and-processor-limits/no-finite-memory-limit',);

/**
 Returned when a cgroup directory's memory files cannot be used.
 */
const UNREADABLE_CGROUP: unique symbol = Symbol('memory-and-processor-limits/unreadable-cgroup-memory',);

/**
 Returned when a cgroup directory states no finite CPU quota.
 */
const NO_CPU_QUOTA: unique symbol = Symbol('memory-and-processor-limits/no-cpu-quota',);

//endregion Paths, constants and absence sentinels

//region Reading files through supplied sources

/**
 Reads one file through the supplied sources, answering
 {@link UNREADABLE_FILE} when the file is absent or cannot be read.

 @param readText - caller's file reader

 @param path - absolute path to read

 @returns file text, or {@link UNREADABLE_FILE}
 */
async function readIfReadable({
  readText,
  path,
}: {
  readonly readText: (path: string,) => Promise<string>;
  readonly path: string;
},): Promise<string | typeof UNREADABLE_FILE> {
  try {
    return await readText(path,);
  }
  catch (error) {
    if (Error.isError(error,))
      return UNREADABLE_FILE;
    throw error;
  }
}

/**
 Reads the cgroup v2 directory path of this process from `/proc/self/cgroup`
 text.

 @param text - text of the membership file

 @returns cgroup path starting with `/`, or {@link NO_CGROUP_PATH} when no v2
 line names one
 */
function cgroupV2PathFrom({ text, }: { readonly text: string; },): string | typeof NO_CGROUP_PATH {
  for (const line of text.split('\n',)) {
    if (!line.startsWith(CGROUP_V2_LINE_PREFIX,))
      continue;
    /**
     Path after the empty controller list and its colon separator.
     */
    const path = line.slice(CGROUP_V2_LINE_PREFIX.length,)
      .trim();
    return path === '' ? NO_CGROUP_PATH : path;
  }
  return NO_CGROUP_PATH;
}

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

//endregion Reading files through supplied sources

//region Control group limits

/**
 Bytes one limit file states, or {@link NO_FINITE_LIMIT} when it states no
 finite limit.

 @param text - content of `memory.max` or `memory.high`

 @returns limit in bytes, or {@link NO_FINITE_LIMIT} for `max` or malformed text
 */
function memoryLimitBytesFrom({ text, }: { readonly text: string; },): number | typeof NO_FINITE_LIMIT {
  /**
   Trimmed single word of the file.
   */
  const word = text.trim();
  if (word === NO_LIMIT_WORD)
    return NO_FINITE_LIMIT;
  /**
   Parsed byte count.
   */
  const bytes = parseNumber(word,);
  return (typeof bytes) === 'symbol' ? NO_FINITE_LIMIT : bytes;
}

/**
 Reclaimable file cache bytes stated by a `memory.stat` text.

 @param text - content of `memory.stat`

 @returns `inactive_file` bytes, or {@link NOT_A_NUMBER} when the line is
 absent or malformed
 */
function inactiveFileBytesFrom({ text, }: { readonly text: string; },): number | typeof NOT_A_NUMBER {
  for (const line of text.split('\n',)) {
    /**
     Words of one counter line: key then value.
     */
    const words = line.trim()
      .split(' ',);
    if (words[0] !== INACTIVE_FILE_KEY)
      continue;
    return parseNumber(
      words[1]
        ?? '',
    );
  }
  return NOT_A_NUMBER;
}

/**
 Cgroup directories this process's cgroup and every ancestor up to the mount
 root hold, leaf first.

 @param cgroupPath - path of the process's own cgroup, starting with `/`

 @returns absolute directory paths, leaf first and mount root last
 */
function cgroupDirectoriesOf({ cgroupPath, }: { readonly cgroupPath: string; },): readonly string[] {
  /**
   Names between the hierarchy's slashes.
   */
  const segments = cgroupPath.split('/',)
    .filter(function hasName(segment,) {
      return segment !== '';
    },);
  /**
   Paths of the root and every prefix, deep to shallow.
   */
  const prefixes: string[] = ['/',];
  for (const [
    index,
    _segment,
  ] of segments.entries()) {
    prefixes.push(
      `/${segments.slice(
        0,
        index + 1,
      )
        .join('/',)}`,
    );
  }
  return prefixes.reverse()
    .map(function directoryOf(prefix,) {
      return resolve(
        CGROUP_MOUNT,
        `.${prefix}`,
      );
    },);
}

/**
 Room one cgroup directory leaves before its memory limit is met.

 @param directory - cgroup directory to read

 @param readText - caller's file reader

 @returns bytes left, `Number.POSITIVE_INFINITY` when the directory states no
 limit, or {@link UNREADABLE_CGROUP} when a required file is unreadable
 */
async function cgroupHeadroomBytesAt({
  directory,
  readText,
}: {
  readonly directory: string;
  readonly readText: (path: string,) => Promise<string>;
},): Promise<number | typeof UNREADABLE_CGROUP> {
  /**
   Text of `memory.max`, required at every level.
   */
  const maxText = await readIfReadable({
    path: resolve(
      directory,
      MEMORY_MAX_FILE,
    ),
    readText,
  },);
  if ((typeof maxText) === 'symbol')
    return UNREADABLE_CGROUP;
  /**
   Text of `memory.current`, required at every level.
   */
  const currentText = await readIfReadable({
    path: resolve(
      directory,
      MEMORY_CURRENT_FILE,
    ),
    readText,
  },);
  if ((typeof currentText) === 'symbol')
    return UNREADABLE_CGROUP;
  /**
   Text of `memory.stat`, whose inactive file cache counts as free.
   */
  const statText = await readIfReadable({
    path: resolve(
      directory,
      MEMORY_STAT_FILE,
    ),
    readText,
  },);
  if ((typeof statText) === 'symbol')
    return UNREADABLE_CGROUP;
  /**
   Parsed `memory.current` bytes.
   */
  const current = parseNumber(currentText,);
  if ((typeof current) === 'symbol')
    return UNREADABLE_CGROUP;
  /**
   Reclaimable file cache bytes.
   */
  const inactiveFile = inactiveFileBytesFrom({ text: statText, },);
  if ((typeof inactiveFile) === 'symbol')
    return UNREADABLE_CGROUP;
  /**
   Text of `memory.high`, absent or `max` when the level sets no soft limit.
   */
  const highText = await readIfReadable({
    path: resolve(
      directory,
      MEMORY_HIGH_FILE,
    ),
    readText,
  },);
  /**
   Hard limit in bytes, or the no-limit sentinel.
   */
  const maxBytes = memoryLimitBytesFrom({ text: maxText, },);
  /**
   Soft limit in bytes, or the no-limit sentinel.
   */
  const highBytes = (typeof highText) === 'symbol'
    ? NO_FINITE_LIMIT
    : memoryLimitBytesFrom({ text: highText, },);
  /**
   Smallest finite limit this directory states.
   */
  const limit = (typeof maxBytes) === 'symbol'
    ? highBytes
    : (typeof highBytes) === 'symbol'
      ? maxBytes
      : Math.min(
        maxBytes,
        highBytes,
      );
  if ((typeof limit) === 'symbol')
    return Number.POSITIVE_INFINITY;
  return Math.max(
    0,
    (limit - current) + inactiveFile,
  );
}

/**
 Reads the CPU quota one cgroup directory states, in whole processors.

 @param directory - cgroup directory to read

 @param readText - caller's file reader

 @returns whole processors, or {@link NO_CPU_QUOTA} when unreadable, unlimited
 or malformed
 */
async function processorsStatedBy({
  directory,
  readText,
}: {
  readonly directory: string;
  readonly readText: (path: string,) => Promise<string>;
},): Promise<number | typeof NO_CPU_QUOTA> {
  /**
   Text of `cpu.max`, or the unreadable sentinel.
   */
  const text = await readIfReadable({
    path: resolve(
      directory,
      CPU_MAX_FILE,
    ),
    readText,
  },);
  if ((typeof text) === 'symbol')
    return NO_CPU_QUOTA;
  /**
   Quota, period and any extra fields of the file.
   */
  const [
    quota,
    period,
    ...rest
  ] = text.trim()
    .split(' ',);
  if ((quota === undefined)
    || (quota === NO_LIMIT_WORD)
    || (period === undefined)
    || (rest.length > 0))
    return NO_CPU_QUOTA;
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
    return NO_CPU_QUOTA;
  return Math.max(
    MINIMUM_PROCESSORS,
    Math.floor(quotaMicroseconds / periodMicroseconds,),
  );
}

//endregion Control group limits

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
