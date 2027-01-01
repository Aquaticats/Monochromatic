/**
 Shared parser helpers for provider usage headers.
 
 @module
 */

export {
  INVALID_RATE_LIMIT_SNAPSHOT,
  INVALID_VALUE,
  clampNumber,
  isUnknownRecord,
  normalizeHeaders,
  parseEpochSecondsHeader,
  parseNumberHeader,
  parseResetHeader,
  parseStringHeader,
  readNumberProperty,
  readRecordProperty,
} from './rate-limit-header-readers.ts';
export type {
  InvalidRateLimitSnapshot,
  InvalidValue,
  UnknownRecord,
} from './rate-limit-header-readers.ts';
export {
  createRateLimitSnapshot,
  isRateLimitSnapshot,
  readResetProperty,
  usedPercentFromLimit,
} from './rate-limit-snapshot-helpers.ts';
