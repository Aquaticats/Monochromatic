/**
 Two-size timing measurement and the linear-growth assertion built on it,
 so a test can separate linear from quadratic growth on an exposing shape
 instead of trusting a complexity comment.

 @module
 */

import {
  clockDescription,
  type MeasurementClock,
  minimumBaseMs,
  resolveClock,
  TwoSizeRatioInputError,
} from './measurement-clock.ts';
import {
  largest,
  smallest,
} from './smallest-and-largest-timing.ts';

//region Measurement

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
 Fastest and slowest paired ratios trimmed from the verdict mean.
 */
const TRIMMED_EXTREMES = 2;

/**
 Smallest round count that trims one fastest and one slowest paired ratio.
 */
const MIN_TRIMMED_ROUNDS = TRIMMED_EXTREMES + 1;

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
 Most measurement series the growth assertion measures before it fails.

 A busy computer can push one sound series above the bound,
 so a series above it is measured again.
 Work that truly grows with the square lands near four times per doubling in every series,
 so a second series confirms the failure,
 while a green test still stops after the first series.
 */
export const MOST_SERIES = 2;

/**
 One series' growth figures in a sentence.

 @param measurement - Timing of one series

 @param maxRatio - Bound the series exceeded

 @returns Sentence naming the series' ratio, sizes, times and the bound

 @example
 ```ts
 seriesOverBoundText({ measurement, maxRatio: 2.5, });
 ```
 */
function seriesOverBoundText({
  measurement,
  maxRatio,
}: {
  readonly measurement: TwoSizeMeasurement;
  readonly maxRatio: number;
},): string {
  /**
   Destructured measurement values,
   each named once for the sentence below.
   */
  const {
    clock,
    base,
    doubled,
  } = measurement;
  /**
   Clock named for the sentence.
   */
  const clockText = clockDescription(clock,);
  /**
   Growth figure the verdict compared,
   named for the printed figure.
   */
  const ratioText = measurement.ratio
    .toFixed(RATIO_DECIMALS,);
  /**
   Base best figure in milliseconds.
   */
  const baseBestText = base.bestMs.toFixed(MS_DECIMALS,);
  /**
   Base worst figure in milliseconds.
   */
  const baseWorstText = base.worstMs.toFixed(MS_DECIMALS,);
  /**
   Doubled best figure in milliseconds.
   */
  const doubledBestText = doubled.bestMs.toFixed(MS_DECIMALS,);
  /**
   Doubled worst figure in milliseconds.
   */
  const doubledWorstText = doubled.worstMs.toFixed(MS_DECIMALS,);
  return `time growth by ${clockText} from ${base.size} to ${doubled.size} inputs is ${ratioText}x per doubling on the trimmed paired ratio (each doubled round over the base round before it, fastest and slowest pairs trimmed), above the ${maxRatio}x bound: base best ${baseBestText} ms (worst ${baseWorstText} ms), doubled best ${doubledBestText} ms (worst ${doubledWorstText} ms)`;
}

/**
 Thrown when measured growth outruns the allowed doubling ratio.
 */
export class TwoSizeRatioError extends Error {
  /**
   Last series' measurement that failed the bound,
   kept so a caller can report the numbers themselves.
   */
  readonly measurement: TwoSizeMeasurement;

  /**
   Every series' measurement above the bound,
   in the order measured,
   so a caller reads the ratios the verdict compared.
   */
  readonly measurements: readonly TwoSizeMeasurement[];

  /**
   Allowed doubling ratio the measurements exceeded.
   */
  readonly maxRatio: number;

  /**
   Builds the failure message from every series it carries.

   @param measurement - Last series' measurement that failed the bound

   @param measurements - Every series' measurement above the bound; defaults to just `measurement`

   @param maxRatio - Allowed doubling ratio the measurements exceeded
   */
  constructor({
    measurement,
    measurements = [measurement],
    maxRatio,
  }: {
    readonly measurement: TwoSizeMeasurement;
    readonly measurements?: readonly TwoSizeMeasurement[];
    readonly maxRatio: number;
  },) {
    /**
     Clock named for the message header.
     */
    const clockText = clockDescription(measurement.clock,);
    /**
     Every series' ratio in the printed form.
     */
    const everyRatio = measurements.map(function ratioOf(series,) {
      const ratioText = series.ratio.toFixed(RATIO_DECIMALS,);
      return `${ratioText}x per doubling`;
    },).join(', ',);
    /**
     One sentence of figures for each series.
     */
    const reports = measurements.map(function reportOf(series, index,) {
      const report = seriesOverBoundText({
        measurement: series,
        maxRatio,
      },);
      return `Series ${String(index + 1,)}: ${report}.`;
    },).join(' ',);
    super(`Time growth by ${clockText} was above the ${maxRatio}x bound in every series measured (${String(measurements.length,)} series). Every series' ratio: ${everyRatio}. ${reports} Author an input whose shape reaches the suspected path (a positive control), prove the path is exercised, and land the one-pass rewrite this bound demands.`);
    this.name = 'TwoSizeRatioError';
    this.measurement = measurement;
    this.measurements = measurements;
    this.maxRatio = maxRatio;
  }
}

/**
 One series' measurement handed to the series verdict,
 answered with the passing measurement once a series is within the bound.
 */
type SeriesVerdict = Generator<void, TwoSizeMeasurement, TwoSizeMeasurement>;

/**
 Result of one step of the series verdict.
 */
type SeriesVerdictStep = IteratorResult<void, TwoSizeMeasurement>;

/**
 Removes the unreachable unfinished step from a finished series verdict.

 @param step - Step that ended the series verdict

 @returns Measurement of the series that passed

 @throws {@link Error} when the verdict ended without a result
 */
function settledVerdict(step: SeriesVerdictStep,): TwoSizeMeasurement {
  if (!step.done) {
    throw new Error('the series verdict ended without a result of either kind',);
  }
  return step.value;
}

/**
 Judges at most `MOST_SERIES` series in turn,
 passing on the first within the bound
 and throwing when every series measured is above it.

 @param maxRatio - Largest acceptable time ratio per doubling

 @returns Iterator taking each series' measurement and answering the passing one

 @throws {@link TwoSizeRatioError} when every measured series exceeds the bound

 @example
 ```ts
 const verdict = seriesVerdict(2.5,);
 verdict.next();
 verdict.next(measurement,);
 ```
 */
function* seriesVerdict(maxRatio: number,): SeriesVerdict {
  /**
   Measurements of the series above the bound so far.
   */
  const overBound: TwoSizeMeasurement[] = [];
  for (let remaining = MOST_SERIES; remaining > 0; remaining -= 1) {
    /**
     Measurement handed in for this series.
     */
    const measurement = yield;
    if (measurement.ratio <= maxRatio) return measurement;
    overBound.push(measurement,);
  }
  /**
   Last series measured, the one that confirmed the failure.
   */
  const measurement = overBound[overBound.length - 1];
  if (measurement === undefined) {
    throw new Error('no series was measured, so the growth bound cannot judge anything',);
  }
  throw new TwoSizeRatioError({
    measurement,
    measurements: overBound,
    maxRatio,
  },);
}

/**
 Runs at most `MOST_SERIES` synchronous measurement series,
 returning the first within the bound.

 @param maxRatio - Largest acceptable time ratio per doubling

 @param measureOneSeries - Measures one series of both sizes

 @returns Measurement of the series within the bound

 @throws {@link TwoSizeRatioInputError} when the bound cannot judge a measurement

 @throws {@link TwoSizeRatioError} when every measured series exceeds the bound

 @example
 ```ts
 assertGrowthOverSeries({ maxRatio: 2.5, measureOneSeries, });
 ```
 */
export function assertGrowthOverSeries({
  maxRatio,
  measureOneSeries,
}: {
  readonly maxRatio: number;
  readonly measureOneSeries: () => TwoSizeMeasurement;
},): TwoSizeMeasurement {
  assertUsableBound(maxRatio,);
  const verdict = seriesVerdict(maxRatio,);
  let step = verdict.next();
  while (!step.done) {
    step = verdict.next(measureOneSeries(),);
  }
  const result = settledVerdict(step,);
  return result;
}

/**
 Runs at most `MOST_SERIES` asynchronous measurement series,
 returning the first within the bound.

 @param maxRatio - Largest acceptable time ratio per doubling

 @param measureOneSeries - Measures one series of both sizes and answers when it finishes

 @returns Measurement of the series within the bound

 @throws {@link TwoSizeRatioInputError} when the bound cannot judge a measurement

 @throws {@link TwoSizeRatioError} when every measured series exceeds the bound

 @example
 ```ts
 await assertGrowthOverSeriesAsync({ maxRatio: 2.5, measureOneSeries, });
 ```
 */
export async function assertGrowthOverSeriesAsync({
  maxRatio,
  measureOneSeries,
}: {
  readonly maxRatio: number;
  readonly measureOneSeries: () => Promise<TwoSizeMeasurement>;
},): Promise<TwoSizeMeasurement> {
  assertUsableBound(maxRatio,);
  const verdict = seriesVerdict(maxRatio,);
  let step = verdict.next();
  /* oxlint-disable no-await-in-loop -- each series is measured alone, one after another */
  while (!step.done) {
    step = verdict.next(await measureOneSeries(),);
  }
  /* oxlint-enable no-await-in-loop */
  const result = settledVerdict(step,);
  return result;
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
 A series above the bound is measured again,
 so a busy computer does not fail a sound test;
 a series within the bound passes at once,
 and only every series above the bound fails,
 naming each series' ratio.

 @param grow - Produces the input at a given size, and owns the exposing shape

 @param run - Work under test; its return value is ignored

 @param size - Base input size to begin with; it is doubled while its base timing is too short for the clock

 @param repeats - Measured rounds per size; these feed the trimmed paired ratio, and it must stay independent of size

 @param clock - Clock to time on; defaults to this thread's processor time, while explicit wall time is affected by other work on the machine

 @param maxRatio - Largest acceptable time ratio per doubling

 @returns The measurement of the series that passed

 @throws {@link TwoSizeRatioError} when every measured series exceeds `maxRatio`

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
  return assertGrowthOverSeries({
    maxRatio,
    measureOneSeries: function measureOneSeries(): TwoSizeMeasurement {
      return measureTwoSizeRatio({
        grow,
        run,
        size,
        repeats,
        clock,
      },);
    },
  },);
}

//endregion Assertion
