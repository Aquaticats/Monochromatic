/**
 The clock a growth measurement reads, and the shortest time each clock can be
 trusted with.

 @module
 */

//region Refusal

/**
 Thrown when the measurement is asked for something it cannot honestly time
 or compute.
 */
export class TwoSizeRatioInputError extends Error {
  /**
   Rejects the measurement request before any timing runs.

   @param message - Why the requested measurement cannot be honest
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'TwoSizeRatioInputError';
  }
}

//endregion Refusal

//region Clock

/**
 Clock a measurement reads.
 threadCpu is the calling thread's processor time,
 which other processes and waiting cannot stretch;
 wall is elapsed real time and is affected by everything else on the machine.
 */
export type MeasurementClock = 'threadCpu' | 'wall';

/**
 Smallest wall-clock base timing this harness reads reliably.
 */
const MIN_BASE_MS = 0.01;

/**
 Smallest thread-CPU base timing this harness reads reliably.
 The operating system accounts thread CPU time about once per millisecond on
 this host, so shorter calls can read zero or a whole tick of error.
 */
const MIN_THREAD_CPU_BASE_MS = 1;

/**
 Microseconds in a millisecond,
 since process.threadCpuUsage answers microseconds.
 */
const MICROSECONDS_PER_MILLISECOND = 1_000;

/**
 Reads the wall clock in milliseconds.

 @returns Elapsed real time in milliseconds
 */
function readWallNowMs(): number {
  return performance.now();
}

/**
 Reads this thread's processor time in milliseconds.

 @returns This thread's user plus system time in milliseconds
 */
function readThreadCpuNowMs(): number {
  /**
   This thread's cumulative CPU usage in microseconds.
   */
  const usage = process.threadCpuUsage();
  return (usage.user + usage.system) / MICROSECONDS_PER_MILLISECOND;
}

/**
 Resolved clock and its reader in milliseconds.
 Shared with the measurement of async work.

 @param clock - Which clock the caller selected

 @returns The clock's name and a reader of its time in milliseconds

 @throws {@link TwoSizeRatioInputError} when the thread CPU clock is asked for and the runtime has none

 @example
 ```ts
 const { nowMs, } = resolveClock('threadCpu',);
 ```
 */
export function resolveClock(clock: MeasurementClock,): {
  readonly name: MeasurementClock;
  readonly nowMs: () => number;
} {
  if (clock === 'wall') {
    return {
      name: 'wall',
      nowMs: readWallNowMs,
    };
  }
  if (((typeof process) === 'undefined')
    || ((typeof process.threadCpuUsage) !== 'function')) {
    throw new TwoSizeRatioInputError('This runtime has no per-thread CPU clock (process.threadCpuUsage), so timing cannot exclude work by other processes; pass clock: \'wall\' to time the wall clock openly, accepting that other work on the machine can distort it.',);
  }
  return {
    name: 'threadCpu',
    nowMs: readThreadCpuNowMs,
  };
}

/**
 Label for the clock in diagnostics.

 @param clock - Clock a measurement used

 @returns Plain name for the clock in a sentence

 @example
 ```ts
 clockDescription('wall',); // 'wall clock time'
 ```
 */
export function clockDescription(clock: MeasurementClock,): string {
  return clock === 'wall' ? 'wall clock time' : 'thread CPU time';
}

/**
 Smallest base timing the measurement clock reads reliably.

 @param clock - Clock a measurement used

 @returns Floor in milliseconds for that clock

 @example
 ```ts
 minimumBaseMs('threadCpu',); // 1
 ```
 */
export function minimumBaseMs(clock: MeasurementClock,): number {
  return clock === 'threadCpu' ? MIN_THREAD_CPU_BASE_MS : MIN_BASE_MS;
}

//endregion Clock
