/**
 Two-size timing measurement and the linear-growth assertion built on it,
 so a test can separate linear from quadratic growth on an exposing shape
 instead of trusting a complexity comment.

 @module
 */

import {
  largest,
  smallest,
} from './smallest-and-largest-timing.ts';

//region Measurement

/**
 Clock a measurement reads.
 threadCpu is the calling thread's processor time,
 which other processes and waiting cannot stretch;
 wall is elapsed real time and is affected by everything else on the machine.
 */
export type MeasurementClock = 'threadCpu' | 'wall';

/**
 Timing of one input size,
 best and worst of the measured rounds.
 */
export type SizeTiming = {
  /**
   Input size the generator produced.
   */
  readonly size: number;
  /**
   Fastest measured round on the measurement's clock,
   the figure the ratio reads.
   */
  readonly bestMs: number;
  /**
   Slowest measured round on the measurement's clock,
   which shows the run-to-run spread the ratio must clear.
   */
  readonly worstMs: number;
};

/**
 Outcome of timing one function at a base size and at its double.
 */
export type TwoSizeMeasurement = {
  /**
   Clock the timings and ratio were taken on.
   */
  readonly clock: MeasurementClock;
  readonly base: SizeTiming;
  readonly doubled: SizeTiming;
  /**
   Trimmed mean of each doubled round over the base round before it.
   Adjacent pairs share frequency and contention drift,
   and trimming one fastest and one slowest pair at three or more rounds
   keeps one outlying pair from deciding the verdict.
   Linear work lands near 2,
   quadratic work near 4.
   */
  readonly ratio: number;
};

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
 Fastest and slowest paired ratios trimmed from the verdict mean.
 */
const TRIMMED_EXTREMES = 2;

/**
 Smallest round count that trims one fastest and one slowest paired ratio.
 */
const MIN_TRIMMED_ROUNDS = TRIMMED_EXTREMES + 1;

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
 */
function clockDescription(clock: MeasurementClock,): string {
  return clock === 'wall' ? 'wall clock time' : 'thread CPU time';
}

/**
 Smallest base timing the measurement clock reads reliably.

 @param clock - Clock a measurement used

 @returns Floor in milliseconds for that clock
 */
function minimumBaseMs(clock: MeasurementClock,): number {
  return clock === 'threadCpu' ? MIN_THREAD_CPU_BASE_MS : MIN_BASE_MS;
}

/**
 How many times a measurement doubles its own base size to reach a time its
 clock can read.

 A test states a size that was enough on the computer it was written on; a
 faster one finishes the same work under the floor (0.66 ms on a rented machine
 for a size that took 1.4 ms at home, 2026-12-25). Six doublings make the
 smallest readable work 64 times cheaper than the stated size needs, and still
 end soon for work that takes no time at any size.
 */
export const MAX_SIZE_DOUBLINGS = 6;

/**
 Whether the fastest base round is long enough for the clock that timed it.

 Shared with the measurement of async work.

 @param clock - Clock the rounds were timed on

 @param pairs - Timed rounds of one base size

 @returns True when a ratio can be read from these rounds

 @example
 ```ts
 baseTimingIsReadable({ clock: 'wall', pairs: [{ baseMs: 1, doubledMs: 2, },], },); // true
 ```
 */
export function baseTimingIsReadable({
  clock,
  pairs,
}: {
  readonly clock: MeasurementClock;
  readonly pairs: readonly TimedPair[];
},): boolean {
  return smallest(pairs.map(function baseOf({ baseMs, },) {
    return baseMs;
  },),) >= minimumBaseMs(clock,);
}

/**
 Rounds discarded before measurement,
 so engine warmup costs cannot masquerade as superlinear growth.
 */
export const WARMUP_ROUNDS = 2;

/**
 Decimal places the printed ratio keeps.
 */
const RATIO_DECIMALS = 2;

/**
 Decimal places the printed millisecond figures keep.
 */
const MS_DECIMALS = 3;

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

/**
 Whether a value behaves like a promise,
 since a thenable return means the work outlives the timing call.

 @param value - Return value of the work under test

 @returns True when awaiting the value would be required to time it
 */
function isThenable(value: unknown,): boolean {
  if ((value === null) || ((typeof value) !== 'object')) return false;
  /**
   Possible then member,
   read once so the membership test cannot mix operators.
   */
  const { then, } = value as { readonly then?: unknown, };
  return (typeof then) === 'function';
}

/**
 Times one call of the work under test.

 @param run - Work under test whose single call is timed

 @param input - Input that call consumes

 @param nowMs - Clock reader the call is timed on

 @returns Elapsed milliseconds of that one call
 */
function timeOne<Input>({
  run,
  input,
  nowMs,
}: {
  run: (input: Input,) => unknown;
  input: Input;
  nowMs: () => number;
},): number {
  /**
   Timestamp before the call on the chosen clock.
   */
  const started = nowMs();
  /**
   Return value of the call,
   inspected only to reject work that finishes after the timing does.
   */
  const returned = run(input,);
  if (isThenable(returned)) {
    throw new TwoSizeRatioInputError('run returned a thenable, so its work outlives the timing call; time synchronous work, or await it outside this helper.',);
  }
  /**
   Timestamp after the call on the chosen clock.
   */
  const finished = nowMs();
  return finished - started;
}

/**
 Trimmed mean of paired growth ratios.

 Folds the ratios one element at a time in constant stack,
 trimming the fastest and slowest pair when at least three rounds ran.

 @param pairRatios - Growth ratios of adjacent base-and-doubled pairs; at least one

 @returns Mean of the retained paired ratios
 */
function trimmedPairedRatio(pairRatios: readonly number[],): number {
  /**
   Sum of every pair ratio seen.
   */
  let sum = 0;
  /**
   Smallest pair ratio seen.
   */
  let smallestRatio = Number.POSITIVE_INFINITY;
  /**
   Largest pair ratio seen.
   */
  let largestRatio = Number.NEGATIVE_INFINITY;
  for (const pairRatio of pairRatios) {
    sum += pairRatio;
    if (pairRatio < smallestRatio) smallestRatio = pairRatio;
    if (pairRatio > largestRatio) largestRatio = pairRatio;
  }
  /**
   Round count that decides whether the fastest and slowest pairs are trimmed.
   */
  const count = pairRatios.length;
  if (count < MIN_TRIMMED_ROUNDS) {
    /**
     Mean when too few rounds ran to trim both extremes.
     */
    const untrimmedMean = sum / count;
    return untrimmedMean;
  }
  /**
   Sum left after removing the fastest and slowest pair.
   */
  const trimmedSum = sum
    - smallestRatio
    - largestRatio;
  /**
   Mean of the retained paired ratios.
   */
  const ratio = trimmedSum / (count - TRIMMED_EXTREMES);
  return ratio;
}

/**
 Refuses a round count or a size whose verdict would mean nothing.
 Shared with the measurement of async work.

 @param repeats - Measured rounds per size

 @param size - Base input size

 @throws {@link TwoSizeRatioInputError} when either cannot give an honest ratio

 @example
 ```ts
 assertMeasurableRequest({ repeats: 9, size: 2_000, },);
 ```
 */
export function assertMeasurableRequest({
  repeats,
  size,
}: {
  readonly repeats: number;
  readonly size: number;
},): void {
  if (repeats < 1) {
    throw new TwoSizeRatioInputError(`repeats must be at least one, since zero rounds leave both round lists empty and the ratio NaN, which passes vacuously; got ${String(repeats)}.`,);
  }
  if (!Number.isSafeInteger(repeats)) {
    throw new TwoSizeRatioInputError(`repeats must be a safe integer, since rounds are counted one at a time; got ${String(repeats)}.`,);
  }
  if (size < 1) {
    throw new TwoSizeRatioInputError(`size must be at least one, since the ratio reads two input sizes; got ${String(size)}.`,);
  }
  if (!Number.isFinite(size)) {
    throw new TwoSizeRatioInputError(`size must be finite, since the ratio reads two input sizes; got ${String(size)}.`,);
  }
}

/**
 One round of each size, timed one after the other.
 */
export type TimedPair = {
  /**
   Milliseconds of the round at the base size.
   */
  readonly baseMs: number;
  /**
   Milliseconds of the round at the doubled size, run right after the base round.
   */
  readonly doubledMs: number;
};

/**
 Turns the timed rounds of both sizes into the measurement.
 Shared with the measurement of async work.

 @param clock - Clock the rounds were timed on

 @param size - Base input size

 @param pairs - Timed rounds, each base round with the doubled round that ran right after it

 @returns Timing of both sizes, their ratio and the clock used

 @throws {@link TwoSizeRatioInputError} when the fastest base round is below what the clock reads reliably

 @example
 ```ts
 measurementFromRounds({ clock: 'wall', size: 1, pairs: [{ baseMs: 1, doubledMs: 2, },], },);
 ```
 */
export function measurementFromRounds({
  clock,
  size,
  pairs,
}: {
  readonly clock: MeasurementClock;
  readonly size: number;
  readonly pairs: readonly TimedPair[];
},): TwoSizeMeasurement {
  /**
   Rounds at the base size.
   */
  const baseRounds = pairs.map(function baseOf({ baseMs, },) {
    return baseMs;
  },);
  /**
   Rounds at the doubled size.
   */
  const doubledRounds = pairs.map(function doubledOf({ doubledMs, },) {
    return doubledMs;
  },);
  /**
   Best and worst of the base-size rounds.
   */
  const base: SizeTiming = {
    size,
    bestMs: smallest(baseRounds,),
    worstMs: largest(baseRounds,),
  };
  /**
   Floor of the clock that took the timings.
   */
  const baseFloorMs = minimumBaseMs(clock,);
  if (base.bestMs < baseFloorMs) {
    throw new TwoSizeRatioInputError(`base ${clockDescription(clock)} timing ${base.bestMs} ms is below the ${baseFloorMs} ms this harness reads reliably, so no growth figure is readable from it; the size was doubled ${MAX_SIZE_DOUBLINGS} times from the one asked for, so give the work under test more to do for each unit of size.`,);
  }
  /**
   Best and worst of the doubled-size rounds.
   */
  const doubled: SizeTiming = {
    size: size * 2,
    bestMs: smallest(doubledRounds,),
    worstMs: largest(doubledRounds,),
  };
  /**
   Growth of each adjacent base-and-doubled pair.
   */
  const pairRatios = pairs.map(function growthOf({
    baseMs,
    doubledMs,
  },) {
    return doubledMs / baseMs;
  },);
  /**
   Trimmed mean of the paired ratios,
   linear in the number of rounds with constant stack.
   */
  const ratio = trimmedPairedRatio(pairRatios,);
  return {
    clock,
    base,
    doubled,
    ratio,
  };
}

/**
 Times `run` on generated inputs at `size` and at its double.

 Two finite sizes estimate growth,
 they do not prove O(n) for unbounded input:
 a ratio near 2 also fits n log n and n^1.2,
 so this separates the linear and quadratic shapes on the caller's input
 and nothing stronger.
 Keep `repeats` independent of `size`,
 since measurement cost is proportional to both.
 Rounds alternate between the two sizes,
 each doubled round is paired with the base round just before it,
 and the ratio is the trimmed mean of those paired ratios,
 so drift in processor frequency or contention hits both arms alike
 and one outlying pair cannot decide the verdict.
 Each size keeps its best and worst round,
 and two warmup rounds at the doubled size run first and are discarded
 (the cold series in `doc/handover/superlinear-cost-dismissal-gate.md`
 is what that buys).

 @param grow - Produces the input at a given size, and owns the exposing shape

 @param run - Work under test; its return value is ignored

 @param size - Base input size to begin with; it is doubled while its base timing is too short for the clock

 @param repeats - Measured rounds per size; these feed the trimmed paired ratio, and it must stay independent of size

 @param clock - Clock to time on; defaults to this thread's processor time, while explicit wall time is affected by other work on the machine

 @returns Timing of both sizes, their ratio and the clock used

 @example
 ```ts
 const measurement = measureTwoSizeRatio({
   grow: (n,) => 'a'.repeat(n,),
   run: (text,) => { for (const char of text) void char; },
   size: 50_000,
 },);
 ```
 */
export function measureTwoSizeRatio<Input>({
  grow,
  run,
  size = 2_000,
  repeats = 9,
  clock = 'threadCpu',
}: {
  grow: (size: number,) => Input;
  run: (input: Input,) => unknown;
  size?: number;
  repeats?: number;
  clock?: MeasurementClock;
},): TwoSizeMeasurement {
  assertMeasurableRequest({
    repeats,
    size,
  },);
  /**
   Resolved clock and its millisecond reader.
   */
  const resolvedClock = resolveClock(clock,);
  /**
   Times every round of one base size and of its double, after the warmup.

   @param baseSize - base size of these rounds

   @returns each base round with the doubled round after it
   */
  function roundsAt(baseSize: number,): readonly TimedPair[] {
    for (let round = 0; round < WARMUP_ROUNDS; round += 1) {
      /**
       Input of one discarded warmup round.
       */
      const warmupInput = grow(baseSize * 2,);
      timeOne({
        run,
        input: warmupInput,
        nowMs: resolvedClock.nowMs,
      },);
    }
    /**
     Measured rounds, each base round with the doubled round after it.
     */
    const pairs: TimedPair[] = [];
    for (let round = 0; round < repeats; round += 1) {
      /**
       Input of one base-size round.
       */
      const baseInput = grow(baseSize,);
      /**
       Elapsed time of one base-size round.
       */
      const baseMs = timeOne({
        run,
        input: baseInput,
        nowMs: resolvedClock.nowMs,
      },);
      /**
       Input of one doubled-size round.
       */
      const doubledInput = grow(baseSize * 2,);
      /**
       Elapsed time of one doubled-size round.
       */
      const doubledMs = timeOne({
        run,
        input: doubledInput,
        nowMs: resolvedClock.nowMs,
      },);
      pairs.push({
        baseMs,
        doubledMs,
      },);
    }
    return pairs;
  }
  /**
   Base size measured so far, and its rounds.
   */
  const measured = {
    size,
    pairs: roundsAt(size,),
  };
  for (let doublings = 0; doublings < MAX_SIZE_DOUBLINGS; doublings += 1) {
    if (baseTimingIsReadable({
      clock: resolvedClock.name,
      pairs: measured.pairs,
    },))
      break;
    measured.size *= 2;
    measured.pairs = roundsAt(measured.size,);
  }
  return measurementFromRounds({
    clock: resolvedClock.name,
    size: measured.size,
    pairs: measured.pairs,
  },);
}

//endregion Measurement

//region Assertion

/**
 Thrown when measured growth outruns the allowed doubling ratio.
 */
export class TwoSizeRatioError extends Error {
  /**
   Measurement that failed the bound,
   kept so a caller can report the numbers themselves.
   */
  readonly measurement: TwoSizeMeasurement;

  /**
   Allowed doubling ratio the measurement exceeded.
   */
  readonly maxRatio: number;

  /**
   Builds the failure message from the measurement it carries.

   @param measurement - Measurement that failed the bound

   @param maxRatio - Allowed doubling ratio the measurement exceeded
   */
  constructor({
    measurement,
    maxRatio,
  }: {
    measurement: TwoSizeMeasurement;
    maxRatio: number;
  },) {
    /**
     Destructured measurement values,
     each named once for the message below.
     */
    const {
      clock,
      base,
      doubled,
    } = measurement;
    /**
     Clock named for the message.
     */
    const clockText = clockDescription(clock,);
    /**
     Base input size,
     named for the message.
     */
    const baseSize = base.size;
    /**
     Doubled input size,
     named for the message.
     */
    const doubledSize = doubled.size;
    /**
     Growth figure the verdict actually compared,
     named for the printed figure.
     */
    const ratioText = measurement.ratio
      .toFixed(RATIO_DECIMALS,);
    /**
     Base best time,
     named for the printed figure.
     */
    const baseBestMs = base.bestMs;
    /**
     Base worst time,
     named for the printed figure.
     */
    const baseWorstMs = base.worstMs;
    /**
     Doubled best time,
     named for the printed figure.
     */
    const doubledBestMs = doubled.bestMs;
    /**
     Doubled worst time,
     named for the printed figure.
     */
    const doubledWorstMs = doubled.worstMs;
    /**
     Base best figure in milliseconds.
     */
    const baseBestText = baseBestMs.toFixed(MS_DECIMALS,);
    /**
     Base worst figure in milliseconds.
     */
    const baseWorstText = baseWorstMs.toFixed(MS_DECIMALS,);
    /**
     Doubled best figure in milliseconds.
     */
    const doubledBestText = doubledBestMs.toFixed(MS_DECIMALS,);
    /**
     Doubled worst figure in milliseconds.
     */
    const doubledWorstText = doubledWorstMs.toFixed(MS_DECIMALS,);
    super(`Time growth by ${clockText} from ${baseSize} to ${doubledSize} inputs is ${ratioText}x per doubling on the trimmed paired ratio (each doubled round over the base round before it, fastest and slowest pairs trimmed), above the ${maxRatio}x bound: base best ${baseBestText} ms (worst ${baseWorstText} ms), doubled best ${doubledBestText} ms (worst ${doubledWorstText} ms). Author an input whose shape reaches the suspected path (a positive control), prove the path is exercised, and land the one-pass rewrite this bound demands.`);
    this.name = 'TwoSizeRatioError';
    this.measurement = measurement;
    this.maxRatio = maxRatio;
  }
}

/**
 Refuses a bound that would reject everything or pass anything.
 Shared with the assertion on async work.

 @param maxRatio - Largest acceptable time ratio per doubling

 @throws {@link TwoSizeRatioInputError} when the bound cannot judge a measurement

 @example
 ```ts
 assertUsableBound(2.5,);
 ```
 */
export function assertUsableBound(maxRatio: number,): void {
  if (maxRatio <= 0) {
    throw new TwoSizeRatioInputError(`maxRatio must be positive, since a non-positive bound rejects everything; got ${String(maxRatio)}.`,);
  }
  if (!Number.isFinite(maxRatio)) {
    throw new TwoSizeRatioInputError(`maxRatio must be finite, since a NaN comparison is false and would pass anything; got ${String(maxRatio)}.`,);
  }
}

/**
 Asserts that doubling the input size stays within `maxRatio` of the base time.

 The bound only reads the caller's input,
 so the caller must supply an exposing shape in `grow`
 and a test that shows the shape reaches the suspected code path;
 a shape that exits early passes a quadratic function
 (`doc/handover/superlinear-cost-dismissal-gate.md`,
 heading `The ratio gate separates the parsers only on an exposing shape`).
 What passing means is that growth stayed near-linear on that shape;
 it is not a proof of O(n) for unbounded input.

 @param grow - Produces the input at a given size, and owns the exposing shape

 @param run - Work under test; its return value is ignored

 @param size - Base input size to begin with; it is doubled while its base timing is too short for the clock

 @param repeats - Measured rounds per size; these feed the trimmed paired ratio, and it must stay independent of size

 @param clock - Clock to time on; defaults to this thread's processor time, while explicit wall time is affected by other work on the machine

 @param maxRatio - Largest acceptable time ratio per doubling

 @returns The measurement that passed

 @throws {@link TwoSizeRatioError} when growth exceeds `maxRatio`

 @example
 ```ts
 expectLinearTimeGrowth({
   grow: (n,) => `z${'  a b'.repeat(n,)}`,
   run: (row,) => parseBinList(row,),
 },);
 ```
 */
export function expectLinearTimeGrowth<Input>({
  grow,
  run,
  size = 2_000,
  repeats = 9,
  maxRatio = 2.5,
  clock = 'threadCpu',
}: {
  grow: (size: number,) => Input;
  run: (input: Input,) => unknown;
  size?: number;
  repeats?: number;
  maxRatio?: number;
  clock?: MeasurementClock;
},): TwoSizeMeasurement {
  assertUsableBound(maxRatio,);
  /**
   Measurement of the two sizes under the bound.
   */
  const measurement = measureTwoSizeRatio({
    grow,
    run,
    size,
    repeats,
    clock,
  },);
  if (measurement.ratio > maxRatio) {
    throw new TwoSizeRatioError({
      measurement,
      maxRatio,
    },);
  }
  return measurement;
}

//endregion Assertion
