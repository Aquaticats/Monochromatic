/**
 Reset-property reading and rate-limit snapshot construction helpers.

 @module
 */

import {
  PERCENT_BASE,
  type RateLimitSnapshot,
} from './rate-limit-types.ts';
import {
  INVALID_RATE_LIMIT_SNAPSHOT,
  INVALID_VALUE,
  type InvalidRateLimitSnapshot,
  type InvalidValue,
  type UnknownRecord,
} from './rate-limit-header-readers.ts';
import { isIsoInstantWithZone, } from './rate-limit-instant-validation.ts';

//region Reset property reading

/**
 Parses reset property from an unknown record.
 
 Accepts only an ISO-8601 instant with a zone (`Z` or an offset) that also names a real time.
 
 @param record - source record
 
 @param key - property key to read
 
 @returns epoch milliseconds, or {@link INVALID_VALUE} when missing or invalid
 
 @example
 ```ts
 readResetProperty({ record: { reset: '2026-06-01T12:00:00Z' }, key: 'reset' });
 ```
 */
export function readResetProperty({
  record,
  key,
}: Readonly<{
  record: UnknownRecord;
  key: string;
}>,): number | InvalidValue {
  /**
   Reset string before timestamp parsing.
   */
  const value = record[key];
  if (((typeof value) !== 'string') || (!isIsoInstantWithZone(value,)))
    return INVALID_VALUE;

  /**

   Parsed reset timestamp in milliseconds.

   */
  const resetAtMs = Date.parse(value,);
  if (!Number.isFinite(resetAtMs,))
    return INVALID_VALUE;

  return resetAtMs;
}

//endregion Reset property reading

//region Snapshot construction and validation

/**
 Computes bounded percentage from used and limit values.
 
 @param used - used quota value
 
 @param limit - total quota value
 
 @returns used percentage clamped to non-negative values
 
 @example
 ```ts
 usedPercentFromLimit({ used: 5, limit: 10 });
 ```
 */
export function usedPercentFromLimit({
  used,
  limit,
}: Readonly<{
  used: number;
  limit: number;
}>,): number | InvalidValue {
  if (limit <= 0)
    return INVALID_VALUE;
  if (used < 0)
    return INVALID_VALUE;

  return Math.max(
    0,
    (used / limit) * PERCENT_BASE,
  );
}

/**
 Creates a generic {@link RateLimitSnapshot} from provider-specific values.
 
 @param key - stable snapshot key
 
 @param label - footer label
 
 @param resetAtMs - reset timestamp in epoch milliseconds
 
 @param windowSeconds - fixed window duration in seconds
 
 @param paceScale - optional elapsed-pace multiplier
 
 @param sampledAtMs - sample timestamp in epoch milliseconds
 
 @param usedPercent - used capacity percentage
 
 @returns generic {@link RateLimitSnapshot}, or {@link INVALID_RATE_LIMIT_SNAPSHOT} when a field is invalid
 
 @example
 ```ts
 createRateLimitSnapshot({
   key: 'demo',
   label: 'demo',
   resetAtMs,
   windowSeconds: 60,
   paceScale: 1,
   sampledAtMs,
   usedPercent: 50,
 });
 ```
 */
export function createRateLimitSnapshot({
  key,
  label,
  resetAtMs,
  windowSeconds,
  paceScale,
  sampledAtMs,
  usedPercent,
}: Readonly<{
  key: string;
  label: string;
  resetAtMs: number;
  windowSeconds: number;
  paceScale: number;
  sampledAtMs: number;
  usedPercent: number;
}>,): RateLimitSnapshot | InvalidRateLimitSnapshot {
  if ((!Number.isFinite(resetAtMs,))
    || (!Number.isFinite(windowSeconds,))
    || (windowSeconds <= 0))
    return INVALID_RATE_LIMIT_SNAPSHOT;
  if ((!Number.isFinite(paceScale,)) || (paceScale <= 0))
    return INVALID_RATE_LIMIT_SNAPSHOT;
  if ((!Number.isFinite(usedPercent,)) || (usedPercent < 0))
    return INVALID_RATE_LIMIT_SNAPSHOT;

  return {
    key,
    label,
    resetAtMs,
    windowSeconds,
    paceScale,
    sampledAtMs,
    usedPercent,
  };
}

/**
 Detects valid parsed rate-limit snapshots.
 
 @param snapshot - optional snapshot from one parser
 
 @returns whether snapshot exists
 
 @example
 ```ts
 isRateLimitSnapshot(INVALID_RATE_LIMIT_SNAPSHOT);
 ```
 */
export function isRateLimitSnapshot(
  snapshot: RateLimitSnapshot | InvalidRateLimitSnapshot,
): snapshot is RateLimitSnapshot {
  return snapshot !== INVALID_RATE_LIMIT_SNAPSHOT;
}

//endregion Snapshot construction and validation
