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
export const REPORT_RESERVE_SHARE_DIVISOR: number = 15;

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

/**
 The divisor of the turn cap that makes the turn last stretch: one quarter of the cap, so a run is steered while it still has
 turns enough to commit and write its report.

 Read on 2026-12-25 from the 109 finished runs under
 `~/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests-run-folders`, from their `feed.jsonl`
 and `summary.json` only: of the 46 runs that made a commit on their own branch and ended with a report, the turns from the
 last commit to the report were 1 at the shortest, 5.5 at the median, 18 at the 75th percentile, 36 at the 90th, 46 at the
 95th and 62 at the longest. The run of 2026-12-25 that ended on its cap of 250 turns had no notice; one quarter of 250 is
 62.5 turns, above the longest measured run, so a quarter of the cap leaves the last stretch measured to cover every run.
 */
export const TURN_STRETCH_SHARE_DIVISOR: number = 4;

/**
 Turns the turn last stretch must hold for the steering message to go at all: one for the answer to the message and one the run
 has left after it.

 The answer is itself a turn. With a single turn left the message would spend it, and a run about to end by itself would end at
 its turn cap instead: with a cap of three, twenty cases of `drive-pi-subagent.unit.test.ts` ended so on 2026-12-25.
 */
export const TURNS_THE_TURN_STRETCH_NEEDS: number = 2;

/**
 How many times the report reserve cuts tools still open and asks for the report.

 Two: the first cuts whatever is open when the reserve is first looked at, and the second cuts a call the run starts after that
 look, which a single look missed (a run with no call open at the reserve that starts a long call just after it). More rounds
 would send a message for every call of a run that ignores the report prompt, and the wall clock already bounds that run.
 */
export const REPORT_RESERVE_CUT_ROUNDS: number = 2;

/**
 Turns before the turn cap ends that the turn last-stretch steering message goes when no option names one: one quarter of the turn
 cap, never fewer than one turn.

 @param turnCap - how many turns the run may start

 @returns the turn last stretch, in turns

 @example
 ```ts
 const turns = turnStretchTurnsForCap({ turnCap: 250, });
 ```
 */
export function turnStretchTurnsForCap({ turnCap, }: { readonly turnCap: number },): number {
  return Math.max(
    1,
    Math.ceil(turnCap / TURN_STRETCH_SHARE_DIVISOR),
  );
}
