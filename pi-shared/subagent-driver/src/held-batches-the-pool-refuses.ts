/**
 Which held batches the pool refuses, and which of those have waited past one pass: the test a session uses to hand a held batch to
 a writer the Pi pools do not answer for.

 The owner set this on 2026-12-01: a held batch is a candidate only when Pi's pool refuses it, never because a pass was full. A batch
 the gate would allow starts on Pi at the starter's next pass, so it is no candidate however long the pass took. The wait of 400
 seconds is one pass of the starter (its 300-second pause) plus the time a pass of four starts took on 2026-12-01 (21:02:14 to
 21:06:26, a little over four minutes for four batches), rounded to 400.

 @module
 */

/**
 The seconds a held batch waits before it is weighed at all: one pass of the starter and the time its longest pass took.
 */
export const HELD_SECONDS = 400;

/**
 The seconds between two lookings at the waiting folder. Twenty is the session's own pause, kept as it was: a candidate that is
 named twenty seconds after it qualified costs nothing, and a folder of a handful of files costs one read.
 */
export const PERIOD_SECONDS = 20;

/**
 One held batch that has waited past one pass, and the gate's answer for it.
 */
export type RefusedHeldBatch = {
  /**
   The file in the waiting folder.
   */
  readonly file: string;

  /**
   How long it has waited, in seconds.
   */
  readonly waitedSeconds: number;

  /**
   The line the gate answered with.
   */
  readonly why: string;
};

/**
 How much of the gate's own line one line carries, which is what a person reads before the rest of it is cut.
 */
const WHY_CHARACTERS = 200;

/**
 Reads the line that names one held batch the pool refuses.

 @param file - the file in the waiting folder

 @param waitedSeconds - how long it has waited

 @param why - the line the gate answered with

 @returns the line

 @example
 ```ts
 const line = overflowCandidateLineOf({ file: '98-a', waitedSeconds: 620, why: 'the pool cut 2 run(s) in the last 15 minutes' },);
 ```
 */
export function overflowCandidateLineOf({
  file,
  waitedSeconds,
  why,
}: RefusedHeldBatch,): string {
  return `OVERFLOW CANDIDATE: ${file} has waited ${String(waitedSeconds,)} seconds, and the pool refuses it: ${why.slice(
    0,
    WHY_CHARACTERS,
  )}`;
}

/**
 Reads the line a wait prints when no held batch was refused past one pass.

 @param boundSeconds - the wait's bound

 @returns the line

 @example
 ```ts
 const line = noCandidateLineOf({ boundSeconds: 600 },);
 ```
 */
export function noCandidateLineOf({ boundSeconds, }: { readonly boundSeconds: number },): string {
  return `no held batch was refused by the pool past one pass before the bound of ${String(Math.trunc(boundSeconds,),)} seconds`;
}
