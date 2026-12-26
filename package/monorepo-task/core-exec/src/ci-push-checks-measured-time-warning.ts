/**
 The warning a push-check leg prints when one package, crate, suite or task took far longer than the measured-time list
 said it would.

 The warning is a GitHub annotation, so a person sees the package and both times on the run's page the same day, before
 the daily update renews the list.

 A leg warning on a ratio alone would fire for every short package whose run-to-run jitter triples two seconds. The
 excess floor keeps such jitter quiet. The 2026-12-26 run that lost 33.5 minutes had `package/music-player/desktop-app`
 listed at 84 s and measured at 830 s: ten times its list and 12.4 minutes beyond it.
 */

/**
 How many times its listed time an item must take before its overrun is worth a warning.
 */
export const MEASURED_TIME_WARNING_RATIO = 2;

/**
 How far beyond its listed time an item must take before its overrun is worth a warning.
 */
export const MEASURED_TIME_WARNING_EXCESS_MILLISECONDS: number = 5 * 60 * 1_000;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 One duration in seconds, as the step lines print them.

 @param milliseconds - the duration

 @returns the duration with one decimal place

 @example
 ```
 secondsTextOf(830_400); // '830.4'
 ```
 */
export function secondsTextOf(milliseconds: number,): string {
  return (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
}

/**
 The warning line for an item that took far longer than its list said, or the empty string when it did not.

 @param item - the package, crate, suite, task address or package part

 @param listedMilliseconds - the time its list said, in milliseconds

 @param measuredMilliseconds - the time it took, in milliseconds

 @returns the `::warning::` line, or the empty string

 @example
 ```ts
 farLongerThanListedWarning({
   item: 'package/a/core',
   listedMilliseconds: 84_000,
   measuredMilliseconds: 830_000,
 });
 ```
 */
export function farLongerThanListedWarning({
  item,
  listedMilliseconds,
  measuredMilliseconds,
}: {
  readonly item: string;
  readonly listedMilliseconds: number;
  readonly measuredMilliseconds: number;
},): string {
  if (listedMilliseconds <= 0) return '';
  if (measuredMilliseconds <= (listedMilliseconds * MEASURED_TIME_WARNING_RATIO)) return '';
  if ((measuredMilliseconds - listedMilliseconds) <= MEASURED_TIME_WARNING_EXCESS_MILLISECONDS) return '';
  return `::warning::${item}: listed ${secondsTextOf(listedMilliseconds,)} s, measured ${
    secondsTextOf(measuredMilliseconds,)
  } s, far longer than its list said`;
}
