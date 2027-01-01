/**
 The time bound of the daily update's calls to `gh`.

 @module
 */

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds one `gh` call may take.
 Measured 2026-11-07: listing open issues took 5.2 seconds for a thousand with bodies and 0.5 seconds for the search the
 update uses. Creating an issue was not measured, because no real issue may be opened to measure it. Ten times the
 slowest listing.
 */
const GH_CALL_SECONDS = 60;

/**
 Longest one `gh` call may take, in milliseconds.
 */
export const GH_CALL_TIMEOUT_MS: number = GH_CALL_SECONDS * MILLISECONDS_PER_SECOND;
