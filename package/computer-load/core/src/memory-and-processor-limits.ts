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
  dirname,
  join,
  resolve,
} from 'node:path';

import {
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
const KIBIBYTE_BYTES = 1024;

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

//endregion Paths and constants

//region Reading files through supplied sources

/**
 Reads one file through the supplied sources, answering `undefined` when the
 file is absent or cannot be read.

 @param readText - caller's file reader

 @param path - absolute path to read

 @returns file text, or `undefined` when it could not be read
 */
async function readIfReadable({
  readText,
  path,
}: {
  readonly readText: (path: string,) => Promise<string>;
  readonly path: string;
},): Promise<string | undefined> {
  try {
    return await readText(path,);
  }
  catch (error) {
    if (Error.isError(error,))
      return undefined;
    throw error;
  }
}

/**
 Reads the cgroup v2 directory path of this process from `/proc/self/cgroup`
 text.

 @param text - text of the membership file

 @returns cgroup path starting with `/`, or `undefined` when no v2 line names
 one
 */
function cgroupV2PathFrom({ text, }: { readonly text: string; },): string | undefined {
  for (const line of text.split('\n',)) {
    if (!line.startsWith(CGROUP_V2_LINE_PREFIX,))
      continue;
    /**
     Path after the empty controller list and its colon separator.
     */
    const path = line.slice(CGROUP_V2_LINE_PREFIX.length,)
      .trim();
    return path === '' ? undefined : path;
  }
  return undefined;
}

/**
 Reads one field's first number from `/proc/meminfo` text.

 @param text - text of `/proc/meminfo`

 @param key - field name before the colon

 @returns number in the file's unit, or `undefined` when absent or unparseable
 */
function meminfoValue({
  text,
  key,
}: {
  readonly text: string;
  readonly key: string;
},): number | undefined {
  for (const line of text.split('\n',)) {
    /**
     Colon separating field name from value.
     */
    const colon = line.indexOf(':',);
    if (colon === (-1))
      continue;
    if (line.slice(
      0,
      colon,
    )
      .trim() !== key)
      continue;
    /**
     First word of the value, which is its number.
     */
    const first = line.slice(colon + 1,)
      .trim()
      .split(' ',)[0]
      ?? '';
    /**
     Parsed number, or the not-a-number sentinel.
     */
    const value = parseNumber(first,);
    return (typeof value) === 'symbol' ? undefined : value;
  }
  return undefined;
}

//endregion Reading files through supplied sources

//region Control group limits

/**
 Bytes one limit file states, or `undefined` when it states no finite limit.

 @param text - content of `memory.max` or `memory.high`

 @returns limit in bytes, `undefined` for `max` or malformed text
 */
function memoryLimitBytesFrom({ text, }: { readonly text: string; },): number | undefined {
  /**
   Trimmed single word of the file.
   */
  const word = text.trim();
  if (word === NO_LIMIT_WORD)
    return undefined;
  /**
   Parsed byte count, or the not-a-number sentinel.
   */
  const bytes = parseNumber(word,);
  return (typeof bytes) === 'symbol' ? undefined : bytes;
}

/**
 Reclaimable file cache bytes stated by a `memory.stat` text.

 @param text - content of `memory.stat`

 @returns `inactive_file` bytes, or `undefined` when the line is absent or
 malformed
 */
function inactiveFileBytesFrom({ text, }: { readonly text: string; },): number | undefined {
  for (const line of text.split('\n',)) {
    /**
     Words of one counter line: key then value.
     */
    const words = line.trim()
      .split(' ',);
    if (words[0] !== INACTIVE_FILE_KEY)
      continue;
    /**
     Parsed counter value, or the not-a-number sentinel.
     */
    const value = parseNumber(
      words[1]
      ?? '',
    );
    return (typeof value) === 'symbol' ? undefined : value;
  }
  return undefined;
}

/**
 Room one cgroup directory leaves before its memory limit is met.

 @param directory - cgroup directory to read

 @param readText - caller's file reader

 @returns bytes left, `Number.POSITIVE_INFINITY` when the directory states no
 limit, or `null` when a required file is unreadable
 */
async function cgroupHeadroomBytesAt({
  directory,
  readText,
}: {
  readonly directory: string;
  readonly readText: (path: string,) => Promise<string>;
},): Promise<number | null> {
  /**
   Text of `memory.max`, required at every level.
   */
  const maxText = await readIfReadable({
    path: join(
      directory,
      MEMORY_MAX_FILE,
    ),
    readText,
  },);
  if (maxText === undefined)
    return null;
  /**
   Text of `memory.current`, required at every level.
   */
  const currentText = await readIfReadable({
    path: join(
      directory,
      MEMORY_CURRENT_FILE,
    ),
    readText,
  },);
  if (currentText === undefined)
    return null;
  /**
   Text of `memory.stat`, whose inactive file cache counts as free.
   */
  const statText = await readIfReadable({
    path: join(
      directory,
      MEMORY_STAT_FILE,
    ),
    readText,
  },);
  if (statText === undefined)
    return null;
  /**
   Parsed `memory.current` bytes.
   */
  const current = parseNumber(currentText,);
  if ((typeof current) === 'symbol')
    return null;
  /**
   Reclaimable file cache bytes.
   */
  const inactiveFile = inactiveFileBytesFrom({ text: statText, },);
  if (inactiveFile === undefined)
    return null;
  /**
   Text of `memory.high`, absent or `max` when the level sets no soft limit.
   */
  const highText = await readIfReadable({
    path: join(
      directory,
      MEMORY_HIGH_FILE,
    ),
    readText,
  },);
  /**
   Hard limit in bytes, or `undefined` when unlimited.
   */
  const maxBytes = memoryLimitBytesFrom({ text: maxText, },);
  /**
   Soft limit in bytes, or `undefined` when unset or unlimited.
   */
  const highBytes = (highText === undefined)
    ? undefined
    : memoryLimitBytesFrom({ text: highText, },);
  /**
   Smallest finite limit this directory states.
   */
  const limit = (maxBytes === undefined)
    ? highBytes
    : (highBytes === undefined)
      ? maxBytes
      : Math.min(
        maxBytes,
        highBytes,
      );
  if (limit === undefined)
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

 @returns whole processors, or `undefined` when unreadable, unlimited or
 malformed
 */
async function processorsStatedBy({
  directory,
  readText,
}: {
  readonly directory: string;
  readonly readText: (path: string,) => Promise<string>;
},): Promise<number | undefined> {
  /**
   Text of `cpu.max`, or `undefined` when it cannot be read.
   */
  const text = await readIfReadable({
    path: join(
      directory,
      CPU_MAX_FILE,
    ),
    readText,
  },);
  if (text === undefined)
    return undefined;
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
    return undefined;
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
    return undefined;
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
   Text of `/proc/meminfo`, or `undefined` when unreadable.
   */
  const meminfoText = await readIfReadable({
    path: MEMINFO_PATH,
    readText: sources.readText,
  },);
  if (meminfoText === undefined)
    return 0;
  /**
   Available memory in the file's kibibytes, or `undefined` when absent.
   */
  const availableKib = meminfoValue({
    key: MEM_AVAILABLE_KEY,
    text: meminfoText,
  },);
  if (availableKib === undefined)
    return 0;
  /**
   Computer's own available bytes, the answer of every fallback.
   */
  const computerAvailable = availableKib * KIBIBYTE_BYTES;
  if ((sources.platform ?? process.platform) !== 'linux')
    return computerAvailable;
  /**
   Text of the process's cgroup membership, or `undefined` when unreadable.
   */
  const selfCgroupText = await readIfReadable({
    path: SELF_CGROUP_PATH,
    readText: sources.readText,
  },);
  if (selfCgroupText === undefined)
    return computerAvailable;
  /**
   Process's cgroup v2 path, or `undefined` when it states none.
   */
  const cgroupPath = cgroupV2PathFrom({ text: selfCgroupText, },);
  if (cgroupPath === undefined)
    return computerAvailable;
  /**
   Mount root of the cgroup v2 hierarchy, included in the walk.
   */
  const root = resolve(CGROUP_MOUNT,);
  /**
   Directory of this process's own cgroup.
   */
  let directory = resolve(
    CGROUP_MOUNT,
    `.${cgroupPath}`,
  );
  /**
   Least room left by the directories read so far.
   */
  let smallest = computerAvailable;
  while (true) {
    /**
     Room this directory leaves, `null` when a required file is unreadable.
     */
    const left = await cgroupHeadroomBytesAt({
      directory,
      readText: sources.readText,
    },);
    if (left === null)
      return computerAvailable;
    if (left < smallest)
      smallest = left;
    if (directory === root)
      return smallest;
    /**
     Parent directory above the current one.
     */
    const parent = dirname(directory,);
    if (parent === directory)
      return smallest;
    directory = parent;
  }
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
   Text of the process's cgroup membership, or `undefined` when unreadable.
   */
  const selfCgroupText = await readIfReadable({
    path: SELF_CGROUP_PATH,
    readText: sources.readText,
  },);
  if (selfCgroupText === undefined)
    return available;
  /**
   Process's cgroup v2 path, or `undefined` when it states none.
   */
  const cgroupPath = cgroupV2PathFrom({ text: selfCgroupText, },);
  if (cgroupPath === undefined)
    return available;
  /**
   Mount root of the cgroup v2 hierarchy, included in the walk.
   */
  const root = resolve(CGROUP_MOUNT,);
  /**
   Directory of this process's own cgroup.
   */
  let directory = resolve(
    CGROUP_MOUNT,
    `.${cgroupPath}`,
  );
  /**
   Smallest finite quota read so far, in whole processors.
   */
  let smallest: number | undefined;
  while (true) {
    /**
     Quota this directory states, or `undefined` when it states none.
     */
    const stated = await processorsStatedBy({
      directory,
      readText: sources.readText,
    },);
    if ((stated !== undefined) && ((smallest === undefined) || (stated < smallest)))
      smallest = stated;
    if (directory === root)
      break;
    /**
     Parent directory above the current one.
     */
    const parent = dirname(directory,);
    if (parent === directory)
      break;
    directory = parent;
  }
  if (smallest === undefined)
    return available;
  return Math.max(
    MINIMUM_PROCESSORS,
    Math.min(
      available,
      smallest,
    ),
  );
}

//endregion Public readings
