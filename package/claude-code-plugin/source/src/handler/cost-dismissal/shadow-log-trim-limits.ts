/**
 Size limits and the measured day of hit records behind the shadow log's trim.

 @module
 */

import { DEFAULT_LOG_MAX_AGE_DAYS, } from '@monochromatic-dev/logger-core/ts/sink/file-retention-policy.ts';

//region Size limits

/**
 Bytes one day of hits-only records took in the log the growth was measured on.

 Measured on 2026-12-07 by one pass over the set-aside log
 (`~/.local/state/monochromatic/cost-dismissal/shadow.jsonl.set-aside-2026-12-02T22-00-because-its-whole-read-took-846-mib-per-hook`),
 which holds 1,597,436 records written between 2026-11-17T18:15:57.487Z and
 2026-12-03T02:58:18.752Z, a span of 15.362746 days:
 5,417 of those records carry a hit and take 1,485,513 bytes,
 274.2 bytes each, 212 the smallest and 917 the largest, which is
 96,695.8 bytes a day, ceiled here so the bound leans towards keeping history.
 The other 1,592,019 records carry no hit, so hits only would have written
 0.47 percent of the log's 318,906,348 bytes.
 */
export const MEASURED_HITS_ONLY_BYTES_PER_DAY: number = 96_696;

/**
 Whole days of hit records a trim leaves in place.

 The same two weeks of history the shared logger keeps its own log trees for,
 `DEFAULT_LOG_MAX_AGE_DAYS` of
 `package/logger/core/src/sink/file-retention-policy.ts`,
 so one retention rule covers every log this project writes.
 */
export const SHADOW_LOG_KEPT_DAYS: number = DEFAULT_LOG_MAX_AGE_DAYS;

/**
 Bytes of the newest whole records a trim keeps: {@link SHADOW_LOG_KEPT_DAYS}
 days of hit records at {@link MEASURED_HITS_ONLY_BYTES_PER_DAY}.
 */
export const SHADOW_LOG_KEPT_BYTES: number = MEASURED_HITS_ONLY_BYTES_PER_DAY * SHADOW_LOG_KEPT_DAYS;

/**
 Bytes past which the log is trimmed.

 One day of grown records above {@link SHADOW_LOG_KEPT_BYTES}, so a trim leaves
 room for a day's hits before the next one: at the measured rate the log holds
 14 to 15 days of records and is rewritten once a day.
 */
export const SHADOW_LOG_MAX_BYTES: number = MEASURED_HITS_ONLY_BYTES_PER_DAY * (SHADOW_LOG_KEPT_DAYS + 1);

//endregion Size limits
