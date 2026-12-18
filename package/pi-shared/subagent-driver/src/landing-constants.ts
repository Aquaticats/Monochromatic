/**
 Fixed values of a landing and a commit on main, each with the measurement or bound it rests on.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';

/**
 Minutes one task of a landing may run.

 The daily update allows a Rust check 30 minutes: its longest failing check took 452 seconds and a cold fuzz compile 584 seconds
 (`package/monorepo-task/core-exec/src/daily-update-check-bounds.ts`). A landing runs whole package checks the same way, so it
 takes the same bound, and a caller that needs another names one with `--check-timeout-seconds`.
 */
const CHECK_TIMEOUT_MINUTES = 30;

/**
 Seconds one `gh` call may take. The daily update measured a listing of a thousand issues at 5.2 seconds and allows a `gh` call
 60 seconds (`package/monorepo-task/core-exec/src/daily-update-check-bounds.ts`), ten times the slowest listing.
 */
const GH_CALL_SECONDS = 60;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Longest one task of a landing may run, in seconds.
 */
export const CHECK_TIMEOUT_SECONDS: number = CHECK_TIMEOUT_MINUTES * SECONDS_PER_MINUTE;

/**
 Longest one task of a landing may run, in milliseconds.
 */
export const CHECK_TIMEOUT_MILLISECONDS: number = CHECK_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND;

/**
 Longest one `gh` call may take, in milliseconds.
 */
export const GH_CALL_TIMEOUT_MILLISECONDS: number = GH_CALL_SECONDS * MILLISECONDS_PER_SECOND;

/**
 The repository the issue settlement acts on unless the caller names another.
 */
export const DEFAULT_ISSUE_REPOSITORY = 'Aquaticats/Monochromatic';
