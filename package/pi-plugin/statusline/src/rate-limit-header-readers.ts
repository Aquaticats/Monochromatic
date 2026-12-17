/**
 Header, record and snapshot parsing helpers for provider usage headers.

 @module
 */

import { nullRecord, } from '@monochromatic-dev/null-record-core/ts';

import {
  MILLISECONDS_PER_SECOND,
  PERCENT_BASE,
  type RateLimitSnapshot,
} from './rate-limit-types.ts';
import { isIsoInstantWithZone, } from './rate-limit-instant-validation.ts';

//region Invalid-value sentinels

/**
 Sentinel returned when a header or object property is missing or invalid.
 */
export const INVALID_VALUE: unique symbol = Symbol('usage header value missing or invalid',);

/**
 Sentinel returned when a provider value cannot produce a snapshot.
 */
export const INVALID_RATE_LIMIT_SNAPSHOT: unique symbol = Symbol('usage rate limit snapshot missing or invalid',);

/**
 Invalid value sentinel type.
 */
export type InvalidValue = typeof INVALID_VALUE;

/**
 Invalid snapshot sentinel type.
 */
export type InvalidRateLimitSnapshot = typeof INVALID_RATE_LIMIT_SNAPSHOT;

/**
 Unknown object record used while parsing provider JSON.
 */
export type UnknownRecord = Readonly<Record<string, unknown>>;

//endregion Invalid-value sentinels

//region Header readers

/**
 Normalizes provider headers to lowercase names.
 
 @param headers - provider response headers from Pi
 
 @returns header record keyed by lowercase header names
 
 @example
 ```ts
 normalizeHeaders({ 'X-Codex-Primary-Used-Percent': '50' });
 ```
 */
export function normalizeHeaders(
  headers: Readonly<Record<string, string>>,
): Record<string, string> {
  /**
   Mutable accumulator filled with lowercase header names.
   */
  const normalizedHeaders = nullRecord<string, string>();

  for (const entry of Object.entries(headers,)) {
    /**
     Header name and value before case normalization.
     */
    const [name, value,] = entry;
    normalizedHeaders[name.toLowerCase()] = value;
  }

  return normalizedHeaders;
}

/**
 Parses a non-negative numeric header.
 
 @param headers - lowercase provider response headers
 
 @param headerName - lowercase header name to parse
 
 @returns numeric value, or {@link INVALID_VALUE} when missing or invalid
 
 @example
 ```ts
 parseNumberHeader({ headers: { count: '10' }, headerName: 'count' });
 ```
 */
export function parseNumberHeader({
  headers,
  headerName,
}: Readonly<{
  headers: Readonly<Record<string, string>>;
  headerName: string;
}>,): number | InvalidValue {
  /**
   Raw header value, if the provider supplied it.
   */
  const rawValue = headers[headerName];
  if (rawValue === undefined)
    return INVALID_VALUE;

  /**

   Numeric header value parsed from the raw string.

   */
  const value = Number(rawValue,);
  if ((!Number.isFinite(value,)) || (value < 0))
    return INVALID_VALUE;

  return value;
}

/**
 Parses a string header and trims whitespace.
 
 @param headers - lowercase provider response headers
 
 @param headerName - lowercase header name to parse
 
 @returns trimmed string value, or {@link INVALID_VALUE} when missing or empty
 
 @example
 ```ts
 parseStringHeader({ headers: { name: ' codex ' }, headerName: 'name' });
 ```
 */
export function parseStringHeader({
  headers,
  headerName,
}: Readonly<{
  headers: Readonly<Record<string, string>>;
  headerName: string;
}>,): string | InvalidValue {
  /**
   Raw header value, if the provider supplied it.
   */
  const rawValue = headers[headerName];
  if (rawValue === undefined)
    return INVALID_VALUE;

  /**

   Trimmed header value.

   */
  const value = rawValue.trim();
  if (value.length === 0)
    return INVALID_VALUE;

  return value;
}

/**
 Parses an RFC 3339 reset header into epoch milliseconds.
 
 @param headers - lowercase provider response headers
 
 @param headerName - lowercase reset header name to parse
 
 @returns epoch milliseconds, or {@link INVALID_VALUE} when missing or invalid
 
 @example
 ```ts
 parseResetHeader({ headers: { reset: '2026-06-01T12:00:00Z' }, headerName: 'reset' });
 ```
 */
export function parseResetHeader({
  headers,
  headerName,
}: Readonly<{
  headers: Readonly<Record<string, string>>;
  headerName: string;
}>,): number | InvalidValue {
  /**
   Raw reset timestamp supplied by the provider.
   */
  const rawValue = headers[headerName];
  if (rawValue === undefined)
    return INVALID_VALUE;

  /**

   Parsed epoch timestamp in milliseconds.

   */
  const resetAtMs = Date.parse(rawValue,);
  if (!Number.isFinite(resetAtMs,))
    return INVALID_VALUE;

  return resetAtMs;
}

/**
 Parses an epoch-seconds reset header into epoch milliseconds.
 
 @param headers - lowercase provider response headers
 
 @param headerName - lowercase reset header name to parse
 
 @returns epoch milliseconds, or {@link INVALID_VALUE} when missing or invalid
 
 @example
 ```ts
 parseEpochSecondsHeader({ headers: { reset: '1704069000' }, headerName: 'reset' });
 ```
 */
export function parseEpochSecondsHeader({
  headers,
  headerName,
}: Readonly<{
  headers: Readonly<Record<string, string>>;
  headerName: string;
}>,): number | InvalidValue {
  /**
   Parsed reset value in seconds.
   */
  const seconds = parseNumberHeader({
    headers,
    headerName,
  },);
  if (seconds === INVALID_VALUE)
    return INVALID_VALUE;

  return seconds * MILLISECONDS_PER_SECOND;
}

//endregion Header readers

//region Numeric clamping

/**
 Clamps numeric value into inclusive range.
 
 @param value - number to clamp
 
 @param min - lower bound
 
 @param max - upper bound
 
 @returns value inside `[min, max]`
 
 @example
 ```ts
 clampNumber({ value: 12, min: 0, max: 10 });
 ```
 */
export function clampNumber({
  value,
  min,
  max,
}: Readonly<{
  value: number;
  min: number;
  max: number;
}>,): number {
  return Math.min(
    max,
    Math.max(
      min,
      value,
    ),
  );
}

//endregion Numeric clamping

//region Record property readers

/**
 Detects object records while parsing JSON.
 
 @param value - unknown value to inspect
 
 @returns whether value is a non-array object
 
 @example
 ```ts
 isUnknownRecord({});
 ```
 */
export function isUnknownRecord(value: unknown,): value is UnknownRecord {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads nested object property from an unknown record.
 
 @param record - source record
 
 @param key - property key to read
 
 @returns nested object, or {@link INVALID_VALUE} when missing or not an object
 
 @example
 ```ts
 readRecordProperty({ record: { nested: {} }, key: 'nested' });
 ```
 */
export function readRecordProperty({
  record,
  key,
}: Readonly<{
  record: UnknownRecord;
  key: string;
}>,): UnknownRecord | InvalidValue {
  /**
   Property value before type narrowing.
   */
  const value = record[key];
  if (!isUnknownRecord(value,))
    return INVALID_VALUE;

  return value;
}

/**
 Reads numeric property from an unknown record.
 
 @param record - source record
 
 @param key - property key to read
 
 @returns finite number, or {@link INVALID_VALUE} when missing or invalid
 
 @example
 ```ts
 readNumberProperty({ record: { used: 42 }, key: 'used' });
 ```
 */
export function readNumberProperty({
  record,
  key,
}: Readonly<{
  record: UnknownRecord;
  key: string;
}>,): number | InvalidValue {
  /**
   Property value before numeric narrowing.
   */
  const value = record[key];
  if (((typeof value) !== 'number') || (!Number.isFinite(value,)))
    return INVALID_VALUE;

  return value;
}

//endregion Record property readers
