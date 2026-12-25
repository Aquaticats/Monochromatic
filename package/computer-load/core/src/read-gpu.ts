/**
 The optional GPU reading of the local resource probe.

 @module
 */

import {
  measuredReading,
  nonMeasuredReading,
  NOT_A_NUMBER,
  parseNumber,
  type GpuProbeAnswer,
  type ResourceReading,
} from './reading-types.ts';

//region Constants

/**
 Fields in one `nvidia-smi` query row: memory used, memory total, utilization.
 */
const GPU_ROW_FIELD_COUNT = 3;

//endregion Constants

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
