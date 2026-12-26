/**
 Reading cgroup v2 limit files of this process and every cgroup above it.

 @module
 */

import { resolve, } from 'node:path';

import {
  NOT_A_NUMBER,
  parseNumber,
} from './reading-types.ts';

//region Paths, constants and absence sentinels

/**
 Mount root of the cgroup v2 hierarchy.
 */
const CGROUP_MOUNT = '/sys/fs/cgroup';

/**
 Prefix of the cgroup v2 line in `/proc/self/cgroup`.
 */
const CGROUP_V2_LINE_PREFIX = '0::';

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
 Returned by a read that answered no text because the file is absent or could
 not be read.
 */
export const UNREADABLE_FILE: unique symbol = Symbol('cgroup file text could not be read',);

/**
 Returned by a read when the file or directory does not exist.
 */
export const MISSING_FILE: unique symbol = Symbol('cgroup file path does not exist',);

/**
 Returned when `/proc/self/cgroup` states no cgroup v2 path.
 */
export const NO_CGROUP_PATH: unique symbol = Symbol('cgroup membership states no version two path',);

/**
 Returned when a memory limit file states `max` or no finite limit.
 */
const NO_FINITE_LIMIT: unique symbol = Symbol('cgroup memory file states max or an unparseable value',);

/**
 Returned when a cgroup directory's memory files cannot be used.
 */
export const UNREADABLE_CGROUP: unique symbol = Symbol('cgroup memory files are unreadable',);

/**
 Returned when a cgroup directory states no finite CPU quota.
 */
export const NO_CPU_QUOTA: unique symbol = Symbol('cgroup cpu file states no finite quota',);

//endregion Paths, constants and absence sentinels

//region Reading files through supplied sources

/**
 Reads one file through the supplied sources, answering
 {@link UNREADABLE_FILE} when the file is absent or cannot be read.

 @param readText - caller's file reader

 @param path - absolute path to read

 @returns file text, {@link MISSING_FILE} when it does not exist, or
 {@link UNREADABLE_FILE} when it could not be read

 @example
 ```ts
 const text = await readIfReadable({ path: '/proc/self/cgroup', readText });
 ```
 */
export async function readIfReadable({
  readText,
  path,
}: {
  readonly readText: (path: string,) => Promise<string>;
  readonly path: string;
},): Promise<string | typeof UNREADABLE_FILE | typeof MISSING_FILE> {
  try {
    return await readText(path,);
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return MISSING_FILE;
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

 @example
 ```ts
 const path = cgroupV2PathFrom({ text: '0::/work/leaf\n' });
 ```
 */
export function cgroupV2PathFrom({ text, }: { readonly text: string; },): string | typeof NO_CGROUP_PATH {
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
 Cgroup directories this process's cgroup and every ancestor up to the mount
 root hold, leaf first.

 @param cgroupPath - path of the process's own cgroup, starting with `/`

 @returns absolute directory paths, leaf first and mount root last

 @example
 ```ts
 const directories = cgroupDirectoriesOf({ cgroupPath: '/work/leaf' });
 ```
 */
export function cgroupDirectoriesOf({ cgroupPath, }: { readonly cgroupPath: string; },): readonly string[] {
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
  return prefixes.toReversed()
    .map(function directoryOf(prefix,) {
      return resolve(
        CGROUP_MOUNT,
        `.${prefix}`,
      );
    },);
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
 Room one cgroup directory leaves before its memory limit is met.

 @param directory - cgroup directory to read

 @param readText - caller's file reader

 @returns bytes left, `Number.POSITIVE_INFINITY` when the directory states no
 limit, or {@link UNREADABLE_CGROUP} when a required file is unreadable

 @example
 ```ts
 const left = await cgroupHeadroomBytesAt({ directory: '/sys/fs/cgroup', readText });
 ```
 */
export async function cgroupHeadroomBytesAt({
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
  if (maxText === MISSING_FILE)
    return Number.POSITIVE_INFINITY;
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

 @example
 ```ts
 const processors = await processorsStatedBy({ directory: '/sys/fs/cgroup', readText });
 ```
 */
export async function processorsStatedBy({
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
