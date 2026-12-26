/**
 The decision for one measured number: the middle of up to three newest measurements, and whether it moved far enough
 from the committed number to write.

 The spread is the largest measured time minus the smallest one among those runs. A change no larger than that spread is
 inside the run-to-run noise the runs themselves showed, so the committed number stays as it is and the file is not
 rewritten every night. A package or file the list does not hold yet is added when a passed run measured it. A number no
 passed run measured keeps its committed value, and no entry is ever deleted.
 */

/**
 How many newest measurements one number takes its middle from.
 */
export const MEASUREMENTS_KEPT = 3;

/**
 What the runs say about one number and whether the committed value moves.
 */
export type RenewedMeasurement = {
  /**
   Whether the committed value moves to {@link value}.
   */
  readonly changed: boolean;
  /**
   The value the data file holds after this renewal: the new one when it moved, otherwise the committed one.
   */
  readonly value: number;
  /**
   The middle of the measurements, before comparing with the committed value.
   */
  readonly medianMilliseconds: number;
  /**
   The largest measurement minus the smallest, in milliseconds.
   */
  readonly spreadMilliseconds: number;
};

/**
 The middle of some measurements: the middle one for an odd count, and the rounded mean of the two middle ones for an
 even count.

 @param measurements - the measurements, in any order

 @returns the middle in milliseconds, or nothing when there are none

 @example
 ```ts
 medianMeasurementOf([100, 300, 200]); // 200
 ```
 */
export function medianMeasurementOf(measurements: readonly number[],): number | undefined {
  if (measurements.length === 0) return undefined;
  /**
   The measurements in ascending order.
   */
  const sorted = [...measurements,].toSorted(function ascending(
    left: number,
    right: number,
  ): number {
    return left - right;
  },);
  /**
   The index of the upper middle measurement.
   */
  const middle = Math.floor(sorted.length / 2,);
  /**
   The upper middle measurement.
   */
  const upper = sorted[middle];
  if (upper === undefined) throw new Error('the middle of a non-empty list is absent',);
  if ((sorted.length % 2) === 1) return upper;
  /**
   The lower middle measurement.
   */
  const lower = sorted[middle - 1];
  if (lower === undefined) throw new Error('the lower middle of an even list is absent',);
  return Math.round((lower + upper) / 2,);
}

/**
 The spread of some measurements: the largest minus the smallest.

 @param measurements - the measurements, in any order

 @returns the spread in milliseconds, or nothing when there are none

 @example
 ```ts
 spreadOfMeasurements([100, 300, 200]); // 200
 ```
 */
export function spreadOfMeasurements(measurements: readonly number[],): number | undefined {
  if (measurements.length === 0) return undefined;
  /**
   The measurements in ascending order.
   */
  const sorted = [...measurements,].toSorted(function ascending(
    left: number,
    right: number,
  ): number {
    return left - right;
  },);
  /**
   The smallest measurement.
   */
  const smallest = sorted[0];
  /**
   The largest measurement.
   */
  const largest = sorted[sorted.length - 1];
  if ((smallest === undefined) || (largest === undefined)) throw new Error('a non-empty list has no ends',);
  return largest - smallest;
}

/**
 What one committed number becomes after some measured runs.

 @param currentMilliseconds - the committed value, or nothing for a number the data file does not hold
 @param measurements - the newest passed measurements, newest first, at most {@link MEASUREMENTS_KEPT}

 @returns the renewed value, or nothing when no passed run measured it

 @example
 ```ts
 renewedMeasurementOf({ measurements: [84_000, 830_000] });
 ```
 */
export function renewedMeasurementOf({
  currentMilliseconds,
  measurements,
}: {
  readonly currentMilliseconds?: number;
  readonly measurements: readonly number[];
},): RenewedMeasurement | undefined {
  /**
   The middle measurement.
   */
  const medianMilliseconds = medianMeasurementOf(measurements,);
  if (medianMilliseconds === undefined) return undefined;
  /**
   The spread between the runs.
   */
  const spreadMilliseconds = spreadOfMeasurements(measurements,);
  if (spreadMilliseconds === undefined) return undefined;
  if (currentMilliseconds === undefined) return {
    changed: true,
    value: medianMilliseconds,
    medianMilliseconds,
    spreadMilliseconds,
  };
  if (Math.abs(medianMilliseconds - currentMilliseconds) <= spreadMilliseconds) return {
    changed: false,
    value: currentMilliseconds,
    medianMilliseconds,
    spreadMilliseconds,
  };
  return {
    changed: true,
    value: medianMilliseconds,
    medianMilliseconds,
    spreadMilliseconds,
  };
}
