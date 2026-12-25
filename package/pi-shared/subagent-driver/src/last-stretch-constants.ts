/**
 The two lengths of a run's last stretch, each read from the same measured finished runs so the numbers are not guesses.

 Both are the options `--last-stretch-seconds` and `--report-reserve-seconds`, and these are their defaults. The measured runs
 were the 62 finished run folders under
 `~/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests-run-folders` (54 ended `idle` and 8
 `wall-clock`), read on 2026-12-25 from their `feed.jsonl` and `summary.json` files only.

 @module
 */

/**
 Seconds before the wall clock ends that the run is sent the steering message telling it how many minutes are left and what to
 do.

 Of the longest tool call of each measured run, the 95th percentile was 901.1 s and the longest was 1,260.2 s (21.0 min: a
 `bash` build call); the p99 of a single finished call over the 9,445 end times recorded was 108.1 s. Twenty-five minutes sits
 above the longest call measured, so a steering message waits out a normal long call behind the run and still leaves the run
 part of the stretch to act on it.
 */
export const LAST_STRETCH_SECONDS = 1_500;

/**
 Seconds before the wall clock ends that the driver keeps for the report: the time from there to the wall clock is what a call
 still open is cut for and a prompt asks for the report.

 In the measured runs the time between the last ended tool call and the last assistant message was 28.5 s at the median, 66.0 s at
 the 90th percentile, 110.1 s at the 95th, 163.8 s at the 99th and 186.7 s at the longest; the last message to process exit took at
 most a further 29.4 s (p99 15.1 s). Five minutes sits above the longest of those last messages plus its exit time, 216.1 s.
 */
export const REPORT_RESERVE_SECONDS = 300;
