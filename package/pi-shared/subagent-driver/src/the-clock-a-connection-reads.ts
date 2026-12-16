/**
 The clock a connection reads for the bounds it decides: milliseconds since the epoch, as `Date.now` gives them.

 A caller that owns a clock hands one in, so a bound is decided by the caller's own time rather than by how the host schedules the
 processes that carry Pi's records. Nothing waits on this clock: it stamps the silence a wait has served, when a compaction was
 reported, and the deadline a wait may not pass.

 @module
 */

/**
 What a clock answers, in milliseconds since the epoch.
 */
export type Clock = () => number;

/**
 The machine's own clock, read anew on every call, so a test that replaces `Date.now` while it runs still owns the time a wait
 reads (`wait-for-an-answer.unit.test.ts` does exactly that).

 @returns the machine's time, in milliseconds since the epoch

 @example
 ```ts
 const now = machineClock();
 ```
 */
export function machineClock(): number {
  return Date.now();
}
