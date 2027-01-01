/**
 Session-local admission for provider-published limits.
 @module
 */

//region Re-exported capacity state and quota reads

export {
  capacityOf,
  type MemberCapacity,
  type MemberSeat,
  noteFailedRequest,
  noteRateLimit,
  noteSizeRefusal,
  noteSpentQuota,
  observedCeiling,
  occupySeat,
  type SpentQuotaAnswer,
} from './member-capacity-state.ts';

export {
  QUOTA_READ_INTERVAL_MS,
  QUOTA_READ_TIMEOUT_MS,
  readAtRefusal,
  readQuotaWithinDeadline,
} from './quota-read-at-refusal.ts';

//endregion Re-exported capacity state and quota reads
