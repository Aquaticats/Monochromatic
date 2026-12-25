/**
 CPU, memory, swap and disk readings of the local resource probe.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  CPU_SAMPLE_INTERVAL_MS,
  measuredReading,
  nonMeasuredReading,
  NOT_A_NUMBER,
  parseNumber,
  statusOfReadError,
  type LocalResourceSources,
  type ResourceReading,
} from './local-resources-types.ts';

//region CPU

/**
 Fewest fields the aggregate cpu line of `/proc/stat` carries.
 */
const MIN_CPU_STAT_FIELDS = 5;

/**
 Fields that add up to all of the processor's time: user, nice, system, idle, iowait, irq, softirq and steal.

 The two after them, guest and guest_nice, are left out, because Linux has already added a virtual machine's time to user
 or nice.
 */
const COUNTED_CPU_STAT_FIELDS = 8;

/**
 Index of the idle field in the aggregate cpu line.
 */
const IDLE_FIELD_INDEX = 3;

/**
 Index of the iowait field in the aggregate cpu line.
 */
const IOWAIT_FIELD_INDEX = 4;

/**
 One `/proc/stat` CPU line's added fields.
 */
type CpuTimes = {
  readonly idle: number;
  readonly total: number;
};

/**
 Parses the aggregate `cpu` line of `/proc/stat`.

 @param text - text of `/proc/stat`

 @returns idle and total jiffies, or the absent sentinel when unreadable

 @example
 ```ts
 parseCpuTimes('cpu  1 2 3 4 5 6 7 8 9 10\n');
 ```
 */
function parseCpuTimes(text: string,): CpuTimes | typeof NOT_A_NUMBER {
  /**
   Lines of `/proc/stat`.
   */
  const lines = text.split('\n',);
  /**
   The aggregate cpu line, or none.
   */
  const cpuLine = lines.find(function isCpuLine(line,) {
    return line.startsWith('cpu ',);
  },);
  if (cpuLine === undefined)
    return NOT_A_NUMBER;
  /**
   Words of the line, whose first one, `cpu`, Linux follows with two spaces.
   */
  const words = cpuLine.split(' ',)
    .filter(function holdsText(word,) {
      return word !== '';
    },);
  /**
   Fields after the `cpu` word, up to the ones that count time again.
   */
  const fields = words.slice(
    1,
    1 + COUNTED_CPU_STAT_FIELDS,
  );
  if (fields.length < MIN_CPU_STAT_FIELDS)
    return NOT_A_NUMBER;
  /**
   Parsed jiffies of every field.
   */
  const values: number[] = [];
  for (const field of fields) {
    /**
     Parsed field.
     */
    const value = parseNumber(field,);
    if ((typeof value) === 'symbol')
      return NOT_A_NUMBER;
    values.push(value,);
  }
  /**
   Idle jiffies, field 4 plus iowait field 5.
   */
  const idle = (values[IDLE_FIELD_INDEX] ?? 0) + (values[IOWAIT_FIELD_INDEX] ?? 0);
  /**
   Total jiffies over every field.
   */
  const total = values.reduce(
    function add(
      sum: number,
      value: number,
    ): number {
      return sum + value;
    },
    0,
  );
  return {
    idle,
    total,
  };
}

/**
 Reads one text file or answers the reading that says why it could not.

 @param path - file to read

 @param resource - resource name

 @param sources - probe sources

 @returns the text, or a non-measured reading

 @example
 ```ts
 const read = await readTextOrReading({ path: '/proc/stat', resource: 'cpu', sources });
 ```
 */
async function readTextOrReading({
  path,
  resource,
  sources,
}: {
  readonly path: string;
  readonly resource: string;
  readonly sources: LocalResourceSources;
},): Promise<{ readonly text: string; } | ResourceReading> {
  try {
    return { text: await sources.readText(path,), };
  }
  catch (error: unknown) {
    return nonMeasuredReading({
      detail: caughtValueText(error,),
      resource,
      source: path,
      status: statusOfReadError(error,),
    },);
  }
}

/**
 Reads the CPU busy fraction from two `/proc/stat` reads an interval apart.

 @param sources - probe sources

 @returns the CPU reading

 @example
 ```ts
 const reading = await readCpu(sources);
 ```
 */
export async function readCpu(sources: LocalResourceSources,): Promise<ResourceReading> {
  /**
   First `/proc/stat` read.
   */
  const firstRead = await readTextOrReading({
    path: '/proc/stat',
    resource: 'cpu',
    sources,
  },);
  if ('status' in firstRead)
    return firstRead;
  await sources.wait(sources.cpuSampleIntervalMs ?? CPU_SAMPLE_INTERVAL_MS,);
  /**
   Second `/proc/stat` read.
   */
  const secondRead = await readTextOrReading({
    path: '/proc/stat',
    resource: 'cpu',
    sources,
  },);
  if ('status' in secondRead)
    return secondRead;
  /**
   First sample.
   */
  const first = parseCpuTimes(firstRead.text,);
  /**
   Second sample.
   */
  const second = parseCpuTimes(secondRead.text,);
  if (((typeof first) === 'symbol') || ((typeof second) === 'symbol')) {
    return nonMeasuredReading({
      detail: 'unparseable /proc/stat cpu line',
      resource: 'cpu',
      source: '/proc/stat',
      status: 'unknown',
    },);
  }
  /**
   Change in total jiffies.
   */
  const totalDelta = second.total - first.total;
  /**
   Change in idle and iowait jiffies.
   */
  const idleDelta = second.idle - first.idle;
  if ((totalDelta <= 0) || (idleDelta < 0)) {
    return nonMeasuredReading({
      detail: 'no positive interval between the two /proc/stat reads',
      resource: 'cpu',
      source: '/proc/stat',
      status: 'unknown',
    },);
  }
  /**
   Busy jiffies of the interval.
   */
  const used = Math.max(
    0,
    totalDelta - idleDelta,
  );
  /**
   Processors: `/proc/stat` gives each a line of its own, `cpu0` and on.
   */
  const processors = secondRead.text
    .split('\n',)
    .filter(function isOneProcessor(line,) {
      /**
       Character after `cpu`, a digit on a processor's own line.
       */
      const after = line.charAt('cpu'.length,);
      return line.startsWith('cpu',)
        && (after >= '0')
        && (after <= '9');
    },)
    .length;
  return {
    ...measuredReading({
      resource: 'cpu',
      source: '/proc/stat',
      total: totalDelta,
      used,
    },),
    ...((processors === 0) ? {} : { processors, }),
  };
}

//endregion CPU

//region Memory and swap

/**
 Parses numeric values of `/proc/meminfo` by key.

 @param text - text of `/proc/meminfo`

 @returns map of field names to numbers, in kB as the file states

 @example
 ```ts
 parseMeminfo('MemTotal: 1024 kB\n');
 ```
 */
function parseMeminfo(text: string,): ReadonlyMap<string, number> {
  /**
   Parsed fields.
   */
  const values = new Map<string, number>();
  for (const line of text.split('\n',)) {
    /**
     Colon separating key from value.
     */
    const at = line.indexOf(':',);
    if (at === (-1))
      continue;
    /**
     Field name.
     */
    const key = line.slice(
      0,
      at,
    )
      .trim();
    /**
     Leading number of the value.
     */
    const first = line.slice(at + 1,)
      .trim()
      .split(' ',)[0]
      ?? '';
    /**
     Parsed number.
     */
    const value = parseNumber(first,);
    if ((typeof value) !== 'symbol') {
      values.set(
        key,
        value,
      );
    }
  }
  return values;
}

/**
 Reads memory and swap readings from one `/proc/meminfo` read.

 @param sources - probe sources

 @returns memory and swap readings

 @example
 ```ts
 const readings = await readMemoryAndSwap(sources);
 ```
 */
export async function readMemoryAndSwap(sources: LocalResourceSources,): Promise<readonly ResourceReading[]> {
  /**
   `/proc/meminfo` read.
   */
  const read = await readTextOrReading({
    path: '/proc/meminfo',
    resource: 'memory',
    sources,
  },);
  if ('status' in read) {
    return [
      read,
      nonMeasuredReading({
        detail: read.detail ?? 'could not read /proc/meminfo',
        resource: 'swap',
        source: '/proc/meminfo',
        status: (read.status === 'absent') ? 'absent' : 'unknown',
      },),
    ];
  }
  /**
   Parsed meminfo fields.
   */
  const values = parseMeminfo(read.text,);
  /**
   Total memory.
   */
  const memTotal = values.get('MemTotal',);
  /**
   Available memory.
   */
  const memAvailable = values.get('MemAvailable',);
  /**
   Readings collected for memory and swap.
   */
  const readings: ResourceReading[] = [];
  if ((memTotal === undefined) || (memTotal <= 0)
    || (memAvailable === undefined)) {
    readings.push(nonMeasuredReading({
      detail: 'MemTotal or MemAvailable is missing or unparseable',
      resource: 'memory',
      source: '/proc/meminfo',
      status: 'unknown',
    },),);
  }
  else {
    readings.push(measuredReading({
      resource: 'memory',
      source: '/proc/meminfo',
      total: memTotal,
      used: Math.max(
        0,
        memTotal - memAvailable,
      ),
    },),);
  }
  /**
   Total swap.
   */
  const swapTotal = values.get('SwapTotal',);
  /**
   Free swap.
   */
  const swapFree = values.get('SwapFree',);
  if (swapTotal === undefined) {
    readings.push(nonMeasuredReading({
      detail: 'SwapTotal is missing or unparseable',
      resource: 'swap',
      source: '/proc/meminfo',
      status: 'unknown',
    },),);
  }
  else if (swapTotal <= 0) {
    readings.push(nonMeasuredReading({
      detail: 'SwapTotal is zero, so swap is skipped',
      resource: 'swap',
      source: '/proc/meminfo',
      status: 'skipped',
    },),);
  }
  else if (swapFree === undefined) {
    readings.push(nonMeasuredReading({
      detail: 'SwapFree is missing or unparseable',
      resource: 'swap',
      source: '/proc/meminfo',
      status: 'unknown',
    },),);
  }
  else {
    readings.push(measuredReading({
      resource: 'swap',
      source: '/proc/meminfo',
      total: swapTotal,
      used: Math.max(
        0,
        swapTotal - swapFree,
      ),
    },),);
  }
  return readings;
}

//endregion Memory and swap

//region Disk

/**
 Reads one filesystem's used fraction with `statfs`.

 @param resource - resource name

 @param path - filesystem path to read

 @param sources - probe sources

 @returns the reading

 @example
 ```ts
 await readDisk({ path: '/data', resource: 'disk-data-dir', sources });
 ```
 */
export async function readDisk({
  path,
  resource,
  sources,
}: {
  readonly path: string;
  readonly resource: string;
  readonly sources: LocalResourceSources;
},): Promise<ResourceReading> {
  /**
   Source name printed in the reading.
   */
  const source = `statfs(${path})`;
  try {
    /**
     Filesystem statistics.
     */
    const stats = await sources.statfs(path,);
    if ((stats.blocks <= 0) || (stats.bsize <= 0)) {
      return nonMeasuredReading({
        detail: 'filesystem reported no blocks',
        resource,
        source,
        status: 'unknown',
      },);
    }
    /**
     Used blocks, never below zero.
     */
    const used = Math.max(
      0,
      stats.blocks - stats.bfree,
    );
    return measuredReading({
      resource,
      source,
      total: stats.blocks,
      used,
    },);
  }
  catch (error: unknown) {
    return nonMeasuredReading({
      detail: caughtValueText(error,),
      resource,
      source,
      status: statusOfReadError(error,),
    },);
  }
}

//endregion Disk
