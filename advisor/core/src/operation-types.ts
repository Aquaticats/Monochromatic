/**
 Advisor operation records shared by scheduling, accounting, and rendering. @module
 */
import type { Usage, } from '@earendil-works/pi-ai';
import type { ReadonlyDeep, } from 'type-fest';

//region Recovery reasons

/**
 Why one provider request was sent, in the words an operator reads.

 `initial` is the first request of an attempt. The other two name the two
 recoveries Advisor performs on an endpoint it already asked:

 - `no-text-lower-reasoning`: a successful answer carried no visible text, so the
   same endpoint is asked the same question one reasoning level down;
 - `size-refusal`: the provider refused a request for its size, so the same
   endpoint is asked again with evidence short enough for the answer it gave.

 Every record carries one, so a reader never has to infer a recovery from an
 absent field.
 */
export type AdvisorRequestRecovery = 'initial'
  | 'no-text-lower-reasoning'
  | 'size-refusal';

//endregion Recovery reasons

//region Dispatch metadata

/**
 One provider request's own facts, recorded before the provider is invoked.

 A model asked again with shorter evidence after refusing a request for its
 size reports each request separately, so one logical attempt holds a record
 for every request it sent.
 */
export type AdvisorDispatchMetadata = {
  /**
   Why this request was sent, absent when it is an attempt's first request.
   */
  readonly recovery?: AdvisorRequestRecovery;
  /**
   Requested reasoning level, absent for non-reasoning models.
   */
  readonly reasoning?: string;
  /**
   Serialized evidence characters this request carries.
   */
  readonly contextChars?: number;
  /**
   Host estimator's count for this request.
   */
  readonly estimatedInputTokens?: number;
  /**
   Whether this request's evidence was cut to fit its budget.
   */
  readonly truncated?: boolean;
};

/**
 What one provider request reported at its own settlement.

 Reporting is optional on the provider boundary, so a host or stand-in that
 does not report leaves its request open until the operation closes it.
 */
export type AdvisorRequestOutcome = {
  /**
   Provider terminal state; absent when the request threw before one arrived.
   */
  readonly stopReason?: string;
  /**
   Provider error text for a terminal state, or the thrown failure's text.
   */
  readonly diagnostic?: string;
  /**
   Usage the terminal response reported, never a streaming partial.
   */
  readonly usage?: ReadonlyDeep<Usage>;
};

//endregion Dispatch metadata

//region Records

/**
 Local attempt lifecycle, independent of remote billing settlement.
 */
export type AdvisorAttemptState = 'preparing' | 'running' | 'succeeded' | 'empty' | 'failed' | 'cancelled';

/**
 Why an operation stopped scheduling or collecting provider responses.
 */
export type AdvisorOperationEnd = 'complete' | 'exhausted' | 'deadline' | 'collection' | 'caller';

/**
 Where one provider request stands.

 `answered` means a terminal provider message arrived, whether it carried a
 review or a provider error; its `stopReason` names which.
 */
export type AdvisorRequestState = 'running' | 'answered' | 'failed' | 'cancelled';

/**
 Why the scheduler started one attempt, beside the recovery its request is.

 This is the decision a recovery reason cannot carry. The ledger cannot derive
 it from the attempts themselves: a second model started while the first one
 still runs is an overlap, while one started after the first settled unusable is
 a fallback, and both read the same from two attempt records, and a recovery
 note calls both `initial` because each one sends its own endpoint's first
 request.

 `no-text-retry` is here because the decision is the scheduler's, though a
 reader of a row already learns it from the attempt's recovery note and the row
 does not print the two twice.
 */
export type AdvisorAttemptStartReason = 'initial' | 'no-text-retry' | 'fallback' | 'hedge';

/**
 One provider request's immutable ledger entry, finalized at its own boundary.

 A logical attempt holds one of these per provider request: a model asked again
 with shorter evidence after refusing a request for its size sent two requests,
 and each keeps its own sizes, times, terminal state, diagnostic, and usage.
 */
export type AdvisorRequestRecord = {
  /**
   Ordinal of this request within its attempt, counting from one.
   */
  readonly request: number;
  /**
   Operation-local identity of the attempt that sent it.
   */
  readonly attemptId: number;
  /**
   Attempt number on this endpoint, as its attempt records it.
   */
  readonly attempt: number;
  /**
   Exact endpoint this request addressed.
   */
  readonly model: string;
  /**
   Why this request was sent.
   */
  readonly recovery: AdvisorRequestRecovery;
  /**
   Local time the request was dispatched, before the provider was invoked.
   */
  readonly dispatchedAtMs: number;
  /**
   Requested reasoning level, absent for non-reasoning models.
   */
  readonly reasoning?: string;
  /**
   Serialized evidence characters this request carried.
   */
  readonly contextChars: number;
  /**
   Host estimator's count for this request.
   */
  readonly estimatedInputTokens: number;
  /**
   Whether this request's evidence was cut to fit its budget.
   */
  readonly truncated: boolean;
  /**
   Where this request stands; never changes once it is final.
   */
  readonly state: AdvisorRequestState;
  /**
   Local finalization time, not proof of remote settlement.
   */
  readonly endedAtMs?: number;
  /**
   Provider terminal state, when one actually arrived.
   */
  readonly stopReason?: string;
  /**
   Provider error text or the thrown failure's text.
   */
  readonly diagnostic?: string;
  /**
   Latest available usage for this request; never a sum of streaming snapshots.
   */
  readonly usage?: ReadonlyDeep<Usage>;
  /**
   Whether usage may omit work after the last observed snapshot.
   */
  readonly usageIncomplete: boolean;
};

/**
 Snapshot of one attempt; later updates replace records rather than mutate published snapshots.
 */
export type AdvisorAttemptRecord = {
  /**
   Operation-local identity, also determining stable display order.
   */
  readonly id: number;
  /**
   Exact endpoint dispatched or being prepared.
   */
  readonly model: string;
  /**
   Registered provider identity used for call-local exclusion.
   */
  readonly provider: string;
  /**
   Attempt number on this endpoint.
   */
  readonly attempt: number;
  /**
   Why this attempt's own request was sent, `initial` for an endpoint's first one.
   */
  readonly recovery: AdvisorRequestRecovery;
  /**
   Every provider request this attempt sent, finalized one by one.
   */
  readonly requests: readonly AdvisorRequestRecord[];
  /**
   Current locally observed state.
   */
  readonly state: AdvisorAttemptState;
  /**
   Scheduling decision that started this attempt, which its own recovery reason
   cannot state; absent only on records written before the operation recorded
   one.
   */
  readonly startReason?: AdvisorAttemptStartReason;
  /**
   Preparation start, included in operation deadline.
   */
  readonly startedAtMs: number;
  /**
   Actual provider invocation time, absent when preparation failed.
   */
  readonly dispatchedAtMs?: number;
  /**
   Local finalization time, not proof of remote cancellation.
   */
  readonly endedAtMs?: number;
  /**
   Requested reasoning level of this attempt's latest request.
   */
  readonly reasoning?: string;
  /**
   Serialized evidence size of this attempt's latest request.
   */
  readonly contextChars: number;
  /**
   Input estimate of this attempt's latest request.
   */
  readonly estimatedInputTokens: number;
  /**
   Whether this attempt's latest request received truncated evidence.
   */
  readonly truncated: boolean;
  /**
   Provider terminal state, when actually received.
   */
  readonly stopReason?: string;
  /**
   Failure or local cancellation explanation.
   */
  readonly diagnostic?: string;
  /**
   Sum of this attempt's requests' latest available usage, each counted once.
   */
  readonly usage?: ReadonlyDeep<Usage>;
  /**
   Whether usage may omit work after the last observed snapshot.
   */
  readonly usageIncomplete: boolean;
};

/**
 Successful review retained without synthesizing or selecting a winner.
 */
export type AdvisorCollectedReview = {
  /**
   Ledger identity for the successful attempt.
   */
  readonly attemptId: number;
  /**
   Canonical model label included with review text.
   */
  readonly model: string;
  /**
   Original visible provider text.
   */
  readonly text: string;
  /**
   Whether output exhausted its response budget.
   */
  readonly lengthLimited: boolean;
};

/**
 Operation snapshot published to progress, final output, and durable diagnostics.
 */
export type AdvisorOperationSnapshot = {
  /**
   Local start before scope and context preparation.
   */
  readonly startedAtMs: number;
  /**
   Original absolute operation limit.
   */
  readonly deadlineAtMs: number;
  /**
   Post-success collection limit, when a usable review exists.
   */
  readonly collectionEndsAtMs?: number;
  /**
   Immutable attempt snapshots in dispatch order.
   */
  readonly attempts: readonly AdvisorAttemptRecord[];
  /**
   Every provider request across those attempts, in dispatch order.
   */
  readonly requests: readonly AdvisorRequestRecord[];
  /**
   Completed usable reviews in dispatch order.
   */
  readonly reviews: readonly AdvisorCollectedReview[];
  /**
   Providers excluded after observed exhausted-credit responses.
   */
  readonly blockedProviders: readonly string[];
  /**
   Aggregate of latest available usage per provider request.
   */
  readonly usage: ReadonlyDeep<Usage>;
  /**
   Whether the aggregate is potentially incomplete.
   */
  readonly usageIncomplete: boolean;
  /**
   Absent while running; locally final once present.
   */
  readonly end?: AdvisorOperationEnd;
};

//endregion Records
