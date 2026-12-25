/**
 The optional GPU reading, the default probe sources, and the local resource
 probe both read.

 @module
 */

import {
  readdir,
  readFile,
  realpath,
  statfs as nodeStatfs,
} from 'node:fs/promises';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import { DATA_DIR, } from '../config.ts';
import { isMissingExecutable, } from '../spawn-errors.ts';
import { readDiskBusy, } from './local-resources-disk-busy.ts';
import {
  readCpu,
  readDisk,
  readMemoryAndSwap,
} from './local-resources-readings.ts';
import {
  LXO_THRESHOLD_PERCENT,
  measuredReading,
  nonMeasuredReading,
  NOT_A_NUMBER,
  parseNumber,
  type GpuProbeAnswer,
  type LocalResourceProbe,
  type LocalResourceSources,
  type ResourceReading,
} from './local-resources-types.ts';

//region Constants

/**
 Milliseconds one `nvidia-smi` query may run.
 */
const GPU_QUERY_TIMEOUT_MS = 5_000;

/**
 Fields in one `nvidia-smi` query row: memory used, memory total, utilization.
 */
const GPU_ROW_FIELD_COUNT = 3;

//endregion Constants

//region Logger

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Logger

//region GPU readings

/**
 One parsed GPU row.
 */
type GpuRow = {
  readonly memoryTotal: number;
  readonly memoryUsed: number;
  readonly utilization: number;
};

/**
 Parses one comma-separated `nvidia-smi` row.

 @param line - one trimmed row

 @returns the parsed row, or the absent sentinel when it is unparseable

 @example
 ```ts
 parseGpuRow('512, 8192, 3');
 ```
 */
function parseGpuRow(line: string,): GpuRow | typeof NOT_A_NUMBER {
  /**
   Comma-separated fields of one GPU row.
   */
  const fields = line.split(',',);
  if (fields.length < GPU_ROW_FIELD_COUNT)
    return NOT_A_NUMBER;
  /**
   Used memory of this row.
   */
  const used = parseNumber(fields[0] ?? '',);
  /**
   Total memory of this row.
   */
  const total = parseNumber(fields[1] ?? '',);
  /**
   Utilization of this row.
   */
  const utilization = parseNumber(fields[2] ?? '',);
  if (((typeof used) === 'symbol') || ((typeof total) === 'symbol')
    || ((typeof utilization) === 'symbol'))
    return NOT_A_NUMBER;
  return {
    memoryTotal: total,
    memoryUsed: used,
    utilization,
  };
}

/**
 Reads optional GPU memory and utilization readings from one query's answer.

 @param answer - answer of the optional GPU query

 @returns one or two readings, or a reading saying why none was measured

 @example
 ```ts
 gpuReadings({ kind: 'measured', text: '512, 8192, 3\n' });
 ```
 */
export function gpuReadings(answer: GpuProbeAnswer,): readonly ResourceReading[] {
  /**
   Source name of the optional GPU query.
   */
  const source = 'nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu';
  if (answer.kind === 'absent') {
    return [nonMeasuredReading({
      detail: 'nvidia-smi is not available',
      resource: 'gpu',
      source,
      status: 'absent',
    },),];
  }
  if (answer.kind === 'failed') {
    return [nonMeasuredReading({
      detail: answer.reason,
      resource: 'gpu',
      source,
      status: 'unknown',
    },),];
  }
  /**
   Non-empty lines of the query's answer.
   */
  const lines = answer.text
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function hasText(line,) {
      return line !== '';
    },);
  if (lines.length === 0) {
    return [nonMeasuredReading({
      detail: 'nvidia-smi printed no GPU row',
      resource: 'gpu',
      source,
      status: 'unknown',
    },),];
  }
  /**
   Parsed rows, or the first unparseable line.
   */
  const parsedRows: GpuRow[] = [];
  for (const line of lines) {
    /**
     Parsed row.
     */
    const row = parseGpuRow(line,);
    if ((typeof row) === 'symbol') {
      return [nonMeasuredReading({
        detail: `unparseable nvidia-smi row: ${line}`,
        resource: 'gpu',
        source,
        status: 'unknown',
      },),];
    }
    parsedRows.push(row,);
  }
  /**
   Sum of used memory over every GPU row.
   */
  const usedMemory = parsedRows.reduce(
    function addUsed(
      sum,
      row
    ) {
      return sum + row.memoryUsed;
    },
    0,
  );
  /**
   Sum of total memory over every GPU row.
   */
  const totalMemory = parsedRows.reduce(
    function addTotal(
      sum,
      row
    ) {
      return sum + row.memoryTotal;
    },
    0,
  );
  /**
   Highest utilization seen.
   */
  const highestUtilization = parsedRows.reduce(
    function addUtilization(
      high,
      row
    ) {
      return Math.max(
        high,
        row.utilization,
      );
    },
    0,
  );
  /**
   Memory reading, measured or explaining why it is unknown.
   */
  const memoryReading = (totalMemory <= 0)
    ? nonMeasuredReading({
      detail: 'nvidia-smi reported no total GPU memory',
      resource: 'gpu-memory',
      source,
      status: 'unknown',
    },)
    : measuredReading({
      resource: 'gpu-memory',
      source,
      total: totalMemory,
      used: usedMemory,
    },);
  return [
    memoryReading,
    measuredReading({
      resource: 'gpu-utilization',
      source,
      total: 100,
      used: highestUtilization,
    },),
  ];
}

/**
 Queries `nvidia-smi` once, telling an absent program from a failing one.

 @returns the query's answer

 @example
 ```ts
 await defaultGpuProbe();
 ```
 */
async function defaultGpuProbe(): Promise<GpuProbeAnswer> {
  try {
    /**
     What `nvidia-smi` printed.
     */
    const result = await nanoSpawn(
      'nvidia-smi',
      [
        '--query-gpu=memory.used,memory.total,utilization.gpu',
        '--format=csv,noheader,nounits',
      ],
      {
        stdin: 'ignore',
        timeout: GPU_QUERY_TIMEOUT_MS,
      },
    );
    return {
      kind: 'measured',
      text: result.stdout,
    };
  }
  catch (error: unknown) {
    if (isMissingExecutable(error,)) {
      return { kind: 'absent', };
    }
    if (error instanceof SubprocessError) {
      /**
       What the failed command wrote.
       */
      const said = `${error.stderr}${error.stdout}`.trim();
      return {
        kind: 'failed',
        reason: `${error.isCanceled ? 'nvidia-smi was stopped at its deadline' : `nvidia-smi exited ${String(error.exitCode,)}`}${(said === '') ? '' : `: ${said}`}`,
      };
    }
    return {
      kind: 'failed',
      reason: caughtValueText(error,),
    };
  }
}

//endregion GPU readings

//region Default sources and probing

/**
 Reads one text file as UTF-8.

 @param path - file path

 @returns file text

 @example
 ```ts
 await readTextFile('/proc/stat');
 ```
 */
async function readTextFile(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Reads filesystem statistics for one path.

 @param path - filesystem path

 @returns filesystem statistics

 @example
 ```ts
 await readStatfs('/fixture/data');
 ```
 */
async function readStatfs(path: string,): Promise<{
  readonly bsize: number;
  readonly blocks: number;
  readonly bfree: number;
  readonly bavail: number;
}> {
  return await nodeStatfs(path,);
}

/**
 Waits one interval.

 @param milliseconds - wait length

 @example
 ```ts
 await waitMs(250);
 ```
 */
async function waitMs(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
}

/**
 Lists one folder's names.

 @param path - folder path

 @returns the names

 @example
 ```ts
 await listNames('/sys/class/block');
 ```
 */
async function listNames(path: string,): Promise<readonly string[]> {
  return await readdir(path,);
}

/**
 Follows every link of a path.

 @param path - path

 @returns the path without links

 @example
 ```ts
 await followLinks('/dev/mapper/root');
 ```
 */
async function followLinks(path: string,): Promise<string> {
  return await realpath(path,);
}

/**
 Milliseconds since this process started, which no clock change moves.

 @returns the milliseconds

 @example
 ```ts
 readClock();
 ```
 */
function readClock(): number {
  return performance.now();
}

/**
 The default local resource sources: this host's `/proc`, `statfs`, `nvidia-smi`
 and `DATA_DIR` plus the current working directory.

 @returns the sources

 @example
 ```ts
 const probe = await probeLocalResources(defaultLocalResourceSources());
 ```
 */
export function defaultLocalResourceSources(): LocalResourceSources {
  return {
    dataDir: DATA_DIR,
    gpu: defaultGpuProbe,
    listDirectory: listNames,
    now: readClock,
    platform: process.platform,
    resolvePath: followLinks,
    readText: readTextFile,
    statfs: readStatfs,
    wait: waitMs,
    worktreeDir: process.cwd(),
  };
}

/**
 Reads the local resources and says whether any measured one reaches the `LXO`
 threshold.

 @param sources - sources to read, defaulting to this host's own

 @returns every reading and the first resource at or above the threshold

 @example
 ```ts
 const probe = await probeLocalResources();
 if (probe.atOrAboveThreshold) console.error(probe.thresholdResource?.resource);
 ```
 */
export async function probeLocalResources(
  sources: LocalResourceSources = defaultLocalResourceSources(),
): Promise<LocalResourceProbe> {
  /**
   Folder of the guests' files.
   */
  const dataDir = sources.dataDir ?? DATA_DIR;
  /**
   Folder the command was started in.
   */
  const worktreeDir = sources.worktreeDir ?? process.cwd();
  /**
   How busy the disks below the two folders are, read while the other resources
   are, so that its interval adds no time.
   */
  const [
    others,
    busy,
  ] = await Promise.all([
    (async function readOthers(): Promise<readonly ResourceReading[]> {
      return [
        await readCpu(sources,),
        ...await readMemoryAndSwap(sources,),
        await readDisk({
          path: dataDir,
          resource: 'disk-data-dir',
          sources,
        },),
        await readDisk({
          path: worktreeDir,
          resource: 'disk-worktree',
          sources,
        },),
        ...gpuReadings(await sources.gpu(),),
      ];
    })(),
    readDiskBusy({
      folders: [
        {
          path: dataDir,
          resource: 'disk-busy-data-dir',
        },
        {
          path: worktreeDir,
          resource: 'disk-busy-worktree',
        },
      ],
      sources,
    },),
  ],);
  /**
   Readings of every resource this host can report.
   */
  const readings: readonly ResourceReading[] = [
    ...others,
    ...busy,
  ];
  /**
   First measured reading at or above the threshold.
   */
  const thresholdResource = readings.find(function atThreshold(reading,) {
    return (reading.status === 'measured') && reading.atOrAboveThreshold;
  },);
  return {
    atOrAboveThreshold: thresholdResource !== undefined,
    readings,
    ...(thresholdResource === undefined ? {} : { thresholdResource, }),
  };
}

//endregion Default sources and probing

//region Describing readings

/**
 Formats one reading into a log line naming its resource, values, fraction and
 source.

 @param reading - reading to describe

 @returns one sentence

 @example
 ```ts
 describeResourceReading(reading);
 ```
 */
export function describeResourceReading(reading: ResourceReading,): string {
  if (reading.status !== 'measured') {
    return `${reading.resource}: ${reading.status}${(reading.detail === undefined) ? '' : ` (${reading.detail})`} from ${reading.source}`;
  }
  return `${reading.resource}: ${String(reading.used,)} of ${String(reading.total,)} (${String(reading.fraction ?? 0,)}), ${reading.atOrAboveThreshold ? 'at or above' : 'below'} the ${String(LXO_THRESHOLD_PERCENT,)}% LXO threshold, read from ${reading.source}`;
}

/**
 Logs every reading of a local probe so a person can see why the work did or did
 not stay local.

 @param probe - probe answer

 @example
 ```ts
 logLocalResourceReadings(probe);
 ```
 */
export function logLocalResourceReadings(probe: LocalResourceProbe,): void {
  /**
   Logger scoped to the probe log.
   */
  const rl = tagged({
    tag: logLocalResourceReadings.name,
    l,
  },);
  for (const reading of probe.readings) {
    rl.info(describeResourceReading(reading,),);
  }
}

//endregion Describing readings
