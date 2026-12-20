/**
 Reads a run unit's CPU quota, its CPU use, and its throttling counters from the control group this process runs in.

 A unit started with `--property=CPUQuota=<percent>%` has the kernel write the quota into its cgroup's `cpu.max`, as two
 numbers: microseconds of CPU allowed in each period, and the period in microseconds. `cpu.stat` carries `usage_usec`, the CPU
 time the unit and every process under it has used, and `nr_periods`, `nr_throttled` and `throttled_usec`, which say whether the
 quota made the unit wait. `--cpu-percent=2` reaches systemd as `CPUQuota=2%`, whose `cpu.max` is `2000 100000`.

 Every read here is best-effort: a missing or unreadable control-group file never hides the ending that was already decided, so the
 caller gets an empty answer and the failure is logged on the driver's own standard error.

 @module
 */

import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import { driverLogger, } from './the-logger-a-driver-reports-through.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';

/**
 Where the unified control-group hierarchy is mounted on a Linux machine.
 */
export const CGROUP_ROOT = '/sys/fs/cgroup';

/**
 The record of this process's own control groups, relative to the process folder.
 */
const SELF_CGROUP_RECORD = 'self/cgroup';

/**
 The file holding a cgroup's CPU quota and period, in microseconds.
 */
const CPU_MAX_FILE_NAME = 'cpu.max';

/**
 The file holding a cgroup's CPU use and throttling counters.
 */
const CPU_STAT_FILE_NAME = 'cpu.stat';

/**
 Microseconds in one second, which turns `throttled_usec` into the seconds a line reports.
 */
const MICROSECONDS_PER_SECOND = 1_000_000;

/**
 Parts in one whole, which turns a quota per period into a percentage.
 */
const PERCENT = 100;

/**
 How many decimal places a computed quota percentage keeps, so a binary floating-point tail is not reported as part of a quota.
 */
const QUOTA_PERCENT_DECIMALS = 3;

/**
 What a unit's `cpu.max` and `cpu.stat` say about its CPU quota and whether the quota throttled it.
 */
export type CpuThrottlingOfAStart = {
  /**
   Microseconds of CPU allowed in one period, as `cpu.max`'s first field writes it.
   */
  readonly quotaMaxMicroseconds: number;

  /**
   The period in microseconds, as `cpu.max`'s second field writes it.
   */
  readonly periodMicroseconds: number;

  /**
   The quota as a percentage of one processor: `2000 100000` is `2`.
   */
  readonly quotaPercent: number;

  /**
   Periods the kernel counted for the unit, from `cpu.stat`'s `nr_periods`.
   */
  readonly periods: number;

  /**
   Periods the kernel throttled the unit, from `cpu.stat`'s `nr_throttled`.
   */
  readonly throttledPeriods: number;

  /**
   Seconds the kernel throttled the unit, from `cpu.stat`'s `throttled_usec`.
   */
  readonly throttledSeconds: number;
};

/**
 A cgroup's quota, parsed from its `cpu.max` text.
 */
export type CpuQuota = {
  /**
   Microseconds of CPU allowed in one period.
   */
  readonly quotaMaxMicroseconds: number;

  /**
   The period in microseconds.
   */
  readonly periodMicroseconds: number;
};

/**
 A cgroup's `cpu.stat` counters, parsed.
 */
export type CpuStatCounters = {
  /**
   CPU time the cgroup and its descendants used, in microseconds.
   */
  readonly usageMicroseconds: number;

  /**
   Periods the kernel counted.
   */
  readonly periods: number;

  /**
   Periods the kernel throttled.
   */
  readonly throttledPeriods: number;

  /**
   Microseconds the kernel throttled the cgroup.
   */
  readonly throttledMicroseconds: number;
};

/**
 Splits one line at its spaces and drops the empty fields a run of spaces leaves.

 @param line - the line to split

 @returns its non-empty fields

 @example
 ```ts
 const fields = wordsInLine({ line: '2000 100000', }); // ['2000', '100000']
 ```
 */
function wordsInLine({ line, }: { readonly line: string },): readonly string[] {
  /**
   The line without its outer spaces.
   */
  const trimmed = line.trim();
  /**
   The fields that hold at least one character.
   */
  const words: string[] = [];
  for (const word of trimmed.split(' ',)) {
    if (word !== '') {
      words.push(word,);
    }
  }
  return words;
}

/**
 Reads the unified cgroup path from a process's `cgroup` record.

 @param text - the process's `cgroup` record

 @returns the unified hierarchy's path when the record names one

 @example
 ```ts
 const { path } = cgroupPathInSelfCgroup({ text: '0::/user.slice/pi-a.service\n', });
 ```
 */
export function cgroupPathInSelfCgroup({ text, }: { readonly text: string },): { readonly path?: string } {
  for (const line of text.split('\n',)) {
    /**
     The line without its outer spaces.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('0::',)) {
      continue;
    }
    /**
     The path after the unified hierarchy marker.
     */
    const path = trimmed.slice('0::'.length,)
      .trim();
    if (path !== '') {
      return { path, };
    }
  }
  return {};
}

/**
 Parses a cgroup's `cpu.max` into its quota and period.

 @param text - the `cpu.max` file's text

 @returns the quota and period when the text holds a finite quota

 @example
 ```ts
 const { quota } = parseCpuMax({ text: '2000 100000\n', });
 ```
 */
export function parseCpuMax({ text, }: { readonly text: string },): { readonly quota?: CpuQuota } {
  /**
   The two fields of the file.
   */
  const fields = wordsInLine({ line: text, },);
  /**
   The quota field in microseconds per period, and the period field in microseconds.
   */
  const [quotaField, periodField,] = fields;
  if ((quotaField === undefined)
    || (periodField === undefined)
    || (quotaField === 'max')) {
    return {};
  }
  /**
   The quota as a number of microseconds per period.
   */
  const quotaMaxMicroseconds = Number(quotaField,);
  /**
   The period as a number of microseconds.
   */
  const periodMicroseconds = Number(periodField,);
  if ((!Number.isFinite(quotaMaxMicroseconds,))
    || (!Number.isFinite(periodMicroseconds,))
    || (quotaMaxMicroseconds <= 0)
    || (periodMicroseconds <= 0)) {
    return {};
  }
  return {
    quota: {
      quotaMaxMicroseconds,
      periodMicroseconds,
    },
  };
}

/**
 Parses a cgroup's `cpu.stat` counters.

 @param text - the `cpu.stat` file's text

 @returns the counters when the text holds a `usage_usec` line

 @example
 ```ts
 const { stat } = parseCpuStat({ text: 'usage_usec 3217812\nnr_periods 1654\nnr_throttled 1652\nthrottled_usec 299451353\n', });
 ```
 */
export function parseCpuStat({ text, }: { readonly text: string },): { readonly stat?: CpuStatCounters } {
  /**
   The numeric fields by name.
   */
  const fields = new Map<string, number>();
  for (const line of text.split('\n',)) {
    /**
     The non-empty fields of one line.
     */
    const words = wordsInLine({ line, },);
    /**
     The field name, such as `usage_usec`, and the field value as written.
     */
    const [name, value,] = words;
    if ((name === undefined) || (value === undefined)) {
      continue;
    }
    /**
     The value as a number, when it is one.
     */
    const parsed = Number(value,);
    if (Number.isFinite(parsed,)) {
      fields.set(
        name,
        parsed,
      );
    }
  }
  /**
   The CPU time the cgroup and its descendants used.
   */
  const usageMicroseconds = fields.get('usage_usec',);
  if (usageMicroseconds === undefined) {
    return {};
  }
  return {
    stat: {
      usageMicroseconds,
      periods: fields.get('nr_periods',) ?? 0,
      throttledPeriods: fields.get('nr_throttled',) ?? 0,
      throttledMicroseconds: fields.get('throttled_usec',) ?? 0,
    },
  };
}

/**
 Says the CPU quota as a percentage of one processor, rounded to three decimal places so a floating-point tail stays out of the
 words a reader sees.

 @param quota - the quota and period

 @returns the percentage of one processor

 @example
 ```ts
 const percent = quotaPercentOf({ quota: { quotaMaxMicroseconds: 2000, periodMicroseconds: 100_000, }, }); // 2
 ```
 */
function quotaPercentOf({ quota, }: { readonly quota: CpuQuota },): number {
  /**
   The percentage before rounding.
   */
  const raw = (quota.quotaMaxMicroseconds / quota.periodMicroseconds) * PERCENT;
  /**
   How many times the rounded value is scaled before dividing back.
   */
  const scale = 10 ** QUOTA_PERCENT_DECIMALS;
  return Math.round(raw * scale) / scale;
}

/**
 Reads this process's control-group folder, from its own `cgroup` record under the process folder.

 @param processFolder - the folder holding `self/cgroup`, `/proc` unless a test gives its own

 @param cgroupRoot - the mounted control-group hierarchy root, `/sys/fs/cgroup` unless a test gives its own

 @returns the cgroup folder when the record named a unified path

 @example
 ```ts
 const { folder } = await cgroupFolderOfThisProcess({ processFolder: '/proc', cgroupRoot: '/sys/fs/cgroup', });
 ```
 */
export async function cgroupFolderOfThisProcess({
  processFolder = '/proc',
  cgroupRoot = CGROUP_ROOT,
}: {
  readonly processFolder?: string;
  readonly cgroupRoot?: string;
} = {},): Promise<{ readonly folder?: string }> {
  try {
    /**
     The text of this process's `cgroup` record.
     */
    const text = await readOrdinaryFile(join(
      processFolder,
      SELF_CGROUP_RECORD,
    ),);
    /**
     The unified path the record names.
     */
    const { path, } = cgroupPathInSelfCgroup({ text, },);
    if (path === undefined) {
      return {};
    }
    return {
      folder: join(
        cgroupRoot,
        path,
      ),
    };
  }
  catch (error) {
    /**
     The logger of this function's own lines.
     */
    const l = tagged({
      l: driverLogger,
      tag: cgroupFolderOfThisProcess.name,
    },);
    l.error(`could not read this process's cgroup record: ${caughtValueText(error,)}`,);
    return {};
  }
}

/**
 Reads a cgroup's CPU quota and throttling counters from its own `cpu.max` and `cpu.stat`.

 @param cgroupFolder - the control-group folder of the unit

 @returns the quota and counters when both files could be read and named a quota

 @example
 ```ts
 const { throttling } = await cpuThrottlingInCgroup({ cgroupFolder: '/sys/fs/cgroup/user.slice/pi-a.service', });
 ```
 */
export async function cpuThrottlingInCgroup({
  cgroupFolder,
}: {
  readonly cgroupFolder: string;
},): Promise<{ readonly throttling?: CpuThrottlingOfAStart }> {
  try {
    /**
     The text of the cgroup's `cpu.max` file.
     */
    const quotaText = await readOrdinaryFile(join(
      cgroupFolder,
      CPU_MAX_FILE_NAME,
    ),);
    /**
     The text of the cgroup's `cpu.stat` file.
     */
    const statText = await readOrdinaryFile(join(
      cgroupFolder,
      CPU_STAT_FILE_NAME,
    ),);
    /**
     The parsed quota and period.
     */
    const { quota, } = parseCpuMax({ text: quotaText, },);
    /**
     The parsed usage and throttling counters.
     */
    const { stat, } = parseCpuStat({ text: statText, },);
    if ((quota === undefined) || (stat === undefined)) {
      return {};
    }
    return {
      throttling: {
        ...quota,
        quotaPercent: quotaPercentOf({ quota, },),
        periods: stat.periods,
        throttledPeriods: stat.throttledPeriods,
        throttledSeconds: stat.throttledMicroseconds / MICROSECONDS_PER_SECOND,
      },
    };
  }
  catch (error) {
    /**
     The logger of this function's own lines.
     */
    const l = tagged({
      l: driverLogger,
      tag: cpuThrottlingInCgroup.name,
    },);
    l.error(`could not read the CPU quota and throttling of ${cgroupFolder}: ${caughtValueText(error,)}`,);
    return {};
  }
}

/**
 Reads the CPU quota and throttling counters of the control group this process runs in.

 @param processFolder - the folder holding `self/cgroup`, `/proc` unless a test gives its own

 @param cgroupRoot - the mounted control-group hierarchy root, `/sys/fs/cgroup` unless a test gives its own

 @returns the quota and counters when this process's cgroup could be read

 @example
 ```ts
 const { throttling } = await cpuThrottlingOfThisProcess();
 ```
 */
export async function cpuThrottlingOfThisProcess({
  processFolder = '/proc',
  cgroupRoot = CGROUP_ROOT,
}: {
  readonly processFolder?: string;
  readonly cgroupRoot?: string;
} = {},): Promise<{ readonly throttling?: CpuThrottlingOfAStart }> {
  /**
   What reading this process's cgroup folder answered.
   */
  const read = await cgroupFolderOfThisProcess({
    processFolder,
    cgroupRoot,
  },);
  /**
   The cgroup folder this process runs in.
   */
  const cgroupFolder = read.folder;
  if (cgroupFolder === undefined) {
    return {};
  }
  return await cpuThrottlingInCgroup({ cgroupFolder, },);
}

/**
 Reads the CPU time the control group of this process had used when Pi answered, which is nothing when Pi did not answer.

 @param answered - whether Pi answered the state ask

 @returns the used microseconds when Pi answered and the file could be read

 @example
 ```ts
 const { usedMicroseconds } = await cpuUsageMicrosecondsWhenPiAnswered({ answered: true, });
 ```
 */
export async function cpuUsageMicrosecondsWhenPiAnswered({
  answered,
}: {
  readonly answered: boolean;
},): Promise<{ readonly usedMicroseconds?: number }> {
  if (!answered) {
    return {};
  }
  return await cpuUsageMicrosecondsOfThisProcess();
}

/**
 Reads the CPU time the control group of this process had used, in microseconds.

 @param processFolder - the folder holding `self/cgroup`, `/proc` unless a test gives its own

 @param cgroupRoot - the mounted control-group hierarchy root, `/sys/fs/cgroup` unless a test gives its own

 @returns the used microseconds when the file could be read

 @example
 ```ts
 const { usedMicroseconds } = await cpuUsageMicrosecondsOfThisProcess();
 ```
 */
export async function cpuUsageMicrosecondsOfThisProcess({
  processFolder = '/proc',
  cgroupRoot = CGROUP_ROOT,
}: {
  readonly processFolder?: string;
  readonly cgroupRoot?: string;
} = {},): Promise<{ readonly usedMicroseconds?: number }> {
  /**
   What reading this process's cgroup folder answered.
   */
  const read = await cgroupFolderOfThisProcess({
    processFolder,
    cgroupRoot,
  },);
  /**
   The cgroup folder this process runs in.
   */
  const cgroupFolder = read.folder;
  if (cgroupFolder === undefined) {
    return {};
  }
  try {
    /**
     The text of the cgroup's `cpu.stat` file.
     */
    const statText = await readOrdinaryFile(join(
      cgroupFolder,
      CPU_STAT_FILE_NAME,
    ),);
    /**
     The parsed counters.
     */
    const { stat, } = parseCpuStat({ text: statText, },);
    return (stat === undefined) ? {} : { usedMicroseconds: stat.usageMicroseconds, };
  }
  catch (error) {
    /**
     The logger of this function's own lines.
     */
    const l = tagged({
      l: driverLogger,
      tag: cpuUsageMicrosecondsOfThisProcess.name,
    },);
    l.error(`could not read CPU use from ${cgroupFolder}: ${caughtValueText(error,)}`,);
    return {};
  }
}
