/**
 The two lengths of a run's last stretch: a share of the run's own wall clock with a ceiling read from measured finished runs,
 so a short run is not told early to begin nothing long.

 Both are the options `--last-stretch-seconds` and `--report-reserve-seconds`, and these are their defaults. The measured runs
 were the 62 finished run folders under
 `~/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests-run-folders` (54 ended `idle` and 8
 `wall-clock`), read on 2026-12-25 from their `feed.jsonl` and `summary.json` files only.

 @module
 */

/**
 The divisor of the wall clock that makes the last stretch's share of it: one fifth, the owner's suggestion of 2026-12-25.
 */
export const LAST_STRETCH_SHARE_DIVISOR: number = 5;

/**
 The divisor of the wall clock that makes the report reserve's share of it: one fifteenth, a third of the stretch's share, so
 the reserve always stays below the stretch and reaches its ceiling just before the stretch reaches its own.
 */
export const REPORT_RESERVE_SHARE_DIVISOR: number = LAST_STRETCH_SHARE_DIVISOR * 3;

/**
 Seconds the last stretch may be at most, chosen from the measured runs: of the longest tool call of each measured run, the 95th
 percentile was 901.1 s and the longest was 1,260.2 s (21.0 min: a `bash` build call); the p99 of a single finished call over
 the 9,445 end times recorded was 108.1 s. A ceiling of 901 s keeps the stretch from eating a long run's work, while a run of
 several hours still gets the stretch measured to wait out a long call.
 */
export const LAST_STRETCH_CEILING_SECONDS: number = 901;

/**
 Seconds the report reserve may be at most: five minutes, above the longest last message of the measured runs plus its exit time,
 186.7 s and 29.4 s (last message after last tool end: median 28.5 s, p95 110.1 s, p99 163.8 s; last message to exit p99 15.1 s).
 */
export const REPORT_RESERVE_CEILING_SECONDS: number = 300;

/**
 Seconds before the wall clock ends that the last-stretch steering message goes when no option names one: one fifth of the wall
 clock, never more than {@link LAST_STRETCH_CEILING_SECONDS}.

 @param wallSeconds - how long the run may last, in seconds

 @returns the last stretch, in seconds

 @example
 ```ts
 const stretch = lastStretchSecondsForWallClock({ wallSeconds: 1_800, });
 ```
 */
export function lastStretchSecondsForWallClock({ wallSeconds, }: { readonly wallSeconds: number },): number {
  return Math.min(
    wallSeconds / LAST_STRETCH_SHARE_DIVISOR,
    LAST_STRETCH_CEILING_SECONDS,
  );
}

/**
 Seconds before the wall clock ends that the report reserve keeps for the report when no option names one: one fifteenth of the
 wall clock, never more than {@link REPORT_RESERVE_CEILING_SECONDS}.

 @param wallSeconds - how long the run may last, in seconds

 @returns the report reserve, in seconds

 @example
 ```ts
 const reserve = reportReserveSecondsForWallClock({ wallSeconds: 1_800, });
 ```
 */
export function reportReserveSecondsForWallClock({ wallSeconds, }: { readonly wallSeconds: number },): number {
  return Math.min(
    wallSeconds / REPORT_RESERVE_SHARE_DIVISOR,
    REPORT_RESERVE_CEILING_SECONDS,
  );
}
