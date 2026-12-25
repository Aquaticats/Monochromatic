/**
 The timing of one input size and the outcome of timing a function at two sizes,
 shared by the measurement and the assertion built on it.

 @module
 */

import type { MeasurementClock, } from './measurement-clock.ts';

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
