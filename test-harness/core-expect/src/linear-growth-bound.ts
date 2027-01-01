/**
 The growth bound, its per-series error, and the series verdict that both the
 synchronous and the asynchronous assertions run.

 @module
 */

import {
  clockDescription,
  TwoSizeRatioInputError,
} from './measurement-clock.ts';
import type { TwoSizeMeasurement, } from './two-size-measurement-types.ts';

//region Constants

/**
 Most measurement series the growth assertion measures before it fails.

 A busy computer can push one sound series above the bound,
 so a series above it is measured again,
 from the larger size it ended at.
 One pass needs more time per item once the items outgrow the processor's fast memory or the engine's young heap,
 and a series with one size on either side of such a step lands above the bound
 (GitHub run 52483772967: 3.35 and 3.03 from 10,000 to 20,000 items, both series at the same two sizes).
 From the larger size on that step is behind.
 Work that truly grows with the square lands near four times per doubling in every series,
 so a second series confirms the failure,
 while a green test still stops after the first series.
 */
export const MOST_SERIES = 2;

/**
 Decimal places the printed ratio keeps.
 */
const RATIO_DECIMALS = 2;

/**
 Decimal places the printed millisecond figures keep.
 */
const MS_DECIMALS = 3;

//endregion Constants

//region Error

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
  const baseBestText = base.bestMs
    .toFixed(MS_DECIMALS,);
  /**
   Base worst figure in milliseconds.
   */
  const baseWorstText = base.worstMs
    .toFixed(MS_DECIMALS,);
  /**
   Doubled best figure in milliseconds.
   */
  const doubledBestText = doubled.bestMs
    .toFixed(MS_DECIMALS,);
  /**
   Doubled worst figure in milliseconds.
   */
  const doubledWorstText = doubled.worstMs
    .toFixed(MS_DECIMALS,);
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
    const everyRatio = measurements
      .map(function ratioOf(series,) {
        /**
         Ratio of this series in printed form.
         */
        const ratioText = series.ratio
          .toFixed(RATIO_DECIMALS,);
        return `${ratioText}x per doubling`;
      },)
      .join(', ',);
    /**
     One sentence of figures for each series.
     */
    const reports = measurements
      .map(function reportOf(
        series: TwoSizeMeasurement,
        index: number,
      ): string {
        /**
         Sentence naming this series' figures.
         */
        const report = seriesOverBoundText({
          measurement: series,
          maxRatio,
        },);
        return `Series ${String(index + 1,)}: ${report}.`;
      },)
      .join(' ',);
    super(`Time growth by ${clockText} was above the ${maxRatio}x bound in every series measured (${String(measurements.length,)} series). Every series' ratio: ${everyRatio}. ${reports} Author an input whose shape reaches the suspected path (a positive control), prove the path is exercised, and land the one-pass rewrite this bound demands.`);
    this.name = 'TwoSizeRatioError';
    this.measurement = measurement;
    this.measurements = measurements;
    this.maxRatio = maxRatio;
  }
}

//endregion Error

//region Verdict

/**
 One series' measurement handed to the series verdict,
 answered with the passing measurement once a series is within the bound.
 */
type SeriesVerdict = Generator<void, TwoSizeMeasurement, TwoSizeMeasurement>;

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
  const measurement = overBound.at(-1,);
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

 @param size - Base size the first series starts at; the next one starts at the larger size of the one before

 @param measureOneSeries - Measures one series of both sizes from the base size it is given

 @returns Measurement of the series within the bound

 @throws {@link TwoSizeRatioInputError} when the bound cannot judge a measurement

 @throws {@link TwoSizeRatioError} when every measured series exceeds the bound

 @example
 ```ts
 assertGrowthOverSeries({ maxRatio: 2.5, size: 2_000, measureOneSeries, });
 ```
 */
export function assertGrowthOverSeries({
  maxRatio,
  size,
  measureOneSeries,
}: {
  readonly maxRatio: number;
  readonly size: number;
  readonly measureOneSeries: (size: number,) => TwoSizeMeasurement;
},): TwoSizeMeasurement {
  assertUsableBound(maxRatio,);
  /**
   Verdict each measured series is handed to.
   */
  const verdict = seriesVerdict(maxRatio,);
  verdict.next();
  /**
   Base size the next series starts at.
   */
  const next = { size, };
  for (;;) {
    /**
     Measurement handed in for the next series.
     */
    const measurement = measureOneSeries(next.size,);
    /**
     Step of the verdict after this series' measurement.
     */
    const step = verdict.next(measurement,);
    if (step.done === true) {
      return step.value;
    }
    next.size = measurement.doubled
      .size;
  }
}

/**
 Runs at most `MOST_SERIES` asynchronous measurement series,
 returning the first within the bound.

 @param maxRatio - Largest acceptable time ratio per doubling

 @param size - Base size the first series starts at; the next one starts at the larger size of the one before

 @param measureOneSeries - Measures one series of both sizes from the base size it is given and answers when it finishes

 @returns Measurement of the series within the bound

 @throws {@link TwoSizeRatioInputError} when the bound cannot judge a measurement

 @throws {@link TwoSizeRatioError} when every measured series exceeds the bound

 @example
 ```ts
 await assertGrowthOverSeriesAsync({ maxRatio: 2.5, size: 2_000, measureOneSeries, });
 ```
 */
export async function assertGrowthOverSeriesAsync({
  maxRatio,
  size,
  measureOneSeries,
}: {
  readonly maxRatio: number;
  readonly size: number;
  readonly measureOneSeries: (size: number,) => Promise<TwoSizeMeasurement>;
},): Promise<TwoSizeMeasurement> {
  assertUsableBound(maxRatio,);
  /**
   Verdict each measured series is handed to.
   */
  const verdict = seriesVerdict(maxRatio,);
  verdict.next();
  /**
   Base size the next series starts at.
   */
  const next = { size, };
  /* oxlint-disable no-await-in-loop -- each series is measured alone, one after another */
  for (;;) {
    /**
     Measurement handed in for the next series.
     */
    const measurement = await measureOneSeries(next.size,);
    /**
     Step of the verdict after this series' measurement.
     */
    const step = verdict.next(measurement,);
    if (step.done === true) {
      return step.value;
    }
    next.size = measurement.doubled
      .size;
  }
  /* oxlint-enable no-await-in-loop */
}

//endregion Verdict

//region Bound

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

//endregion Bound
