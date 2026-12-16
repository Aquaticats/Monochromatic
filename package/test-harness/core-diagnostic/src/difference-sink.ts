/**
 Bounded line sink and pair-stack types shared by every difference walk
 module ({@link ./value-walk.ts},
 {@link ./value-walk-collections.ts}).

 Split out so the walk modules share plumbing without importing each
 other.

 @module
 */

//region Difference sink

/**
 Collector bounding how many difference lines render,
 counting the rest so the overflow marker can name them.
 */
export type DifferenceSink = {
  /**
   Lines rendered so far, up to the cap.
   */
  readonly lines: string[];
  /**
   Lines counted past the cap, named by the overflow marker.
   */
  suppressed: number;
  /**
   Cap on rendered lines.
   */
  readonly max: number;
};

/**
 Records one difference line,
 rendering it while under the cap and counting it past the cap so output
 never grows with a pathological input.

 @param sink - collector for this difference computation

 @param line - rendered difference line

 @mutates sink - Appends the line or increments the suppressed count.

 @example
 ```ts
 pushLine({ sink: { lines: [], suppressed: 0, max: 2, }, line: 'only in actual: 1', },);
 ```
 */
export function pushLine({
  sink,
  line,
}: {
  readonly sink: DifferenceSink;
  readonly line: string;
},): void {
  if (sink.lines
    .length
    < sink.max)
    sink.lines
      .push(line,);
  else
    sink.suppressed += 1;
}

//endregion Difference sink

/**
 One compared pair waiting on the difference walk's work stack,
 with the prefix naming where the difference sits.
 */
export type WalkStep = {
  /**
   Value the comparison found.
   */
  readonly actual: unknown;
  /**
   Value the comparison listed.
   */
  readonly expected: unknown;
  /**
   Text opening every difference line below this pair.
   */
  readonly prefix: string;
};
