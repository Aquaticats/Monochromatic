/**
 Operation-owned attempt snapshots with one request entry per provider dispatch.

 Progress and final accounting share this source.

 @module
 */
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { Usage, } from '@earendil-works/pi-ai';
import type { ReadonlyDeep, } from 'type-fest';
import type {
  AdvisorAttemptRecord,
  AdvisorCollectedReview,
  AdvisorOperationEnd,
  AdvisorOperationSnapshot,
  AdvisorRequestRecord,
} from './operation-types.ts';
import { aggregateAdvisorUsage, } from './operation-usage.ts';

/**
 Ledger logger root.
 */
const l = tagged({ tag: 'advisor/operation-ledger', },);

/**
 Attempt carrying its own requests as the ledger finalized them, and their usage.
 
 @param attempt - published attempt snapshot
 
 @param requests - every finalized request entry
 
 @returns attempt carrying its requests' entries and the sum of their available
 usage, or the attempt unchanged when none of its requests reported any
 */
function withRequestUsage(
  attempt: AdvisorAttemptRecord,
  requests: readonly AdvisorRequestRecord[],
): AdvisorAttemptRecord {
  /**
   Requests this attempt sent, in the state the ledger finalized them in.
   */
  const own = requests
    .filter(function mine(entry: AdvisorRequestRecord,): boolean {
      return entry.attemptId
        === attempt.id;
    },);
  /**
   Usage those requests reported, each counted once.
   */
  const usages = own
    .flatMap(function available(entry: AdvisorRequestRecord,): readonly ReadonlyDeep<Usage>[] {
      return entry.usage === undefined ? [] : [entry.usage,];
    },);
  return {
    ...attempt,
    requests: own,
    ...(usages.length === 0 ? {} : { usage: aggregateAdvisorUsage(usages,), }),
  };
}

//region Ledger

/**
 Own immutable published records behind a frozen operation-local capability.
 
 @param timing - original absolute operation boundaries
 
 @returns ledger accessors and locally owned update methods
 
 @example
 ```ts
 const ledger = createAdvisorOperationLedger({ startedAtMs: 0, deadlineAtMs: 1000 });
 ```
 */
export function createAdvisorOperationLedger(timing: {
  readonly startedAtMs: number;
  readonly deadlineAtMs: number;
},): AdvisorOperationLedger {
  /**
   Attempts indexed by local identity.
   */
  const attempts = new Map<number, AdvisorAttemptRecord>();
  /**
   Provider requests indexed by the identity of the attempt that sent them.
   */
  const requests = new Map<number, Map<number, AdvisorRequestRecord>>();
  /**
   Usable reviews indexed by their successful attempt.
   */
  const reviews = new Map<number, AdvisorCollectedReview>();
  /**
   Provider exclusions discovered by this operation only.
   */
  const blocked = new Set<string>();
  /**
   Optional boundaries owned by this operation, never shared between calls.
   */
  const state: {
    collectionEndsAtMs?: number;
    end?: AdvisorOperationEnd
  } = {};

  /**
   Every request this operation sent, in dispatch order.
   */
  function allRequests(): readonly AdvisorRequestRecord[] {
    return [...requests.values(),].flatMap(function inOrder(byAttempt: Map<number, AdvisorRequestRecord>,): readonly AdvisorRequestRecord[] {
      return [...byAttempt.values(),];
    },);
  }

  /**
   Insert or replace an attempt snapshot while the operation is open.
   
   @param value - detached attempt metadata
   
   @example
   ```ts
   ledger.record(attempt);
   ```
   */
  function record(value: AdvisorAttemptRecord,): void {
    if (state.end !== undefined)
      return;
    attempts.set(
      value.id,
      value,
    );
  }

  /**
   Find an existing attempt without inventing a placeholder for an inconsistent identity.
   
   @param id - operation-local attempt identity
   
   @returns current immutable record, carrying its requests and their usage
   
   @throws when no such attempt was started
   
   @example
   ```ts
   const current = ledger.attempt(1);
   ```
   */
  function attempt(id: number,): AdvisorAttemptRecord {
    /**
     Latest attempt snapshot.
     */
    const value = attempts.get(id,);
    if (value === undefined)
      throw new Error(`advisor: unknown attempt ${String(id,)}`,);
    return withRequestUsage(
      value,
      allRequests(),
    );
  }

  /**
   Open or replace one provider request entry while the operation is open.
   
   A request's entry is written once before its provider is invoked and again
   as it reports usage and settlement, so replacing it never rewrites another
   request's history.
   
   @param value - detached request metadata
   
   @example
   ```ts
   ledger.recordRequest(entry);
   ```
   */
  function recordRequest(value: AdvisorRequestRecord,): void {
    if (state.end !== undefined)
      return;
    /**
     This attempt's requests, created when it sends its first one.
     */
    const byAttempt = requests.get(value.attemptId,);
    if (byAttempt === undefined) {
      requests.set(
        value.attemptId,
        new Map([[value.request, value,],],),
      );
      return;
    }
    byAttempt.set(
      value.request,
      value,
    );
  }

  /**
   Retain original usable text and establish the collection boundary only once.
   
   @param review - original usable text and identity
   
   @param collectionEndsAtMs - proposed first-success cutoff
   
   @example
   ```ts
   ledger.collect({ review, collectionEndsAtMs: 1000 });
   ```
   */
  function collect({
    review,
    collectionEndsAtMs,
  }: {
    readonly review: AdvisorCollectedReview;
    readonly collectionEndsAtMs: number;
  },): void {
    if (state.end !== undefined)
      return;
    reviews.set(
      review.attemptId,
      review,
    );
    state.collectionEndsAtMs ??= Math.min(
      collectionEndsAtMs,
      timing.deadlineAtMs,
    );
  }

  /**
   Exclude a provider after observed credit exhaustion.
   
   @param provider - registered provider identity
   
   @example
   ```ts
   ledger.blockProvider('fixture-provider');
   ```
   */
  function blockProvider(provider: string,): void {
    if (state.end !== undefined)
      return;
    tagged({
      tag: blockProvider.name,
      l,
    },)
      .debug(`excluding provider for this operation: ${provider}`,);
    blocked.add(provider,);
  }

  /**
   Seal records, locally cancel pending attempts, and finalize their open requests.
   
   @param end - reason scheduling and collection ended
   
   @param now - local cutoff timestamp
   
   @example
   ```ts
   ledger.finish({ end: 'collection', now: 1000 });
   ```
   */
  function finish({
    end,
    now,
  }: {
    readonly end: AdvisorOperationEnd;
    readonly now: number
  },): void {
    if (state.end !== undefined)
      return;
    for (const value of attempts.values()) {
      if ((value.state === 'running') || (value.state === 'preparing')) {
        attempts.set(
          value.id,
          {
            ...value,
            state: 'cancelled',
            endedAtMs: now,
            diagnostic: `${end}: cancellation requested; remote settlement not confirmed`,
            usageIncomplete: true,
          },
        );
      }
    }
    for (const byAttempt of requests.values()) {
      for (const entry of byAttempt.values()) {
        if (entry.state !== 'running')
          continue;
        byAttempt.set(
          entry.request,
          {
            ...entry,
            state: 'cancelled',
            endedAtMs: now,
            diagnostic: `${end}: cancellation requested; remote settlement not confirmed`,
            usageIncomplete: true,
          },
        );
      }
    }
    state.end = end;
  }

  /**
   Publish detached containers counting each request's available usage once.
   
   @returns snapshot safe to retain across later callbacks
   
   @example
   ```ts
   const progress = ledger.snapshot();
   ```
   */
  function snapshot(): AdvisorOperationSnapshot {
    /**
     Every request this operation sent, in dispatch order.
     */
    const entries = allRequests();
    /**
     Stable attempt order inherited from insertion, each carrying its own requests' usage.
     */
    const records = [...attempts.values(),]
      .map(function withUsage(value: AdvisorAttemptRecord,): AdvisorAttemptRecord {
        return withRequestUsage(
          value,
          entries,
        );
      },);
    return {
      ...timing,
      ...state,
      attempts: records,
      requests: entries,
      reviews: [...reviews.values(),].toSorted(function byAttempt(
        left: AdvisorCollectedReview,
        right: AdvisorCollectedReview,
      ): number {
        return left.attemptId - right.attemptId;
      },),
      blockedProviders: [...blocked,],
      usage: aggregateAdvisorUsage(entries.flatMap(function available(value: AdvisorRequestRecord,): readonly ReadonlyDeep<Usage>[] {
        return value.usage === undefined ? [] : [value.usage,];
      },),),
      usageIncomplete: records.some(function incomplete(value: AdvisorAttemptRecord,): boolean { return value.usageIncomplete; },),
    };
  }

  return Object.freeze({
    record,
    attempt,
    recordRequest,
    collect,
    blockProvider,
    finish,
    snapshot,
  },);
}

/**
 Operation-local ledger capability.
 */
export type AdvisorOperationLedger = {
  /**
   Replace an attempt's current snapshot.
   */
  readonly record: (value: AdvisorAttemptRecord) => void;
  /**
   Resolve an existing attempt identity.
   */
  readonly attempt: (id: number) => AdvisorAttemptRecord;
  /**
   Open or replace one provider request entry.
   */
  readonly recordRequest: (value: AdvisorRequestRecord) => void;
  /**
   Retain one usable review and initialize collection timing.
   */
  readonly collect: (options: {
    readonly review: AdvisorCollectedReview;
    readonly collectionEndsAtMs: number
  }) => void;
  /**
   Exclude one provider within this operation.
   */
  readonly blockProvider: (provider: string) => void;
  /**
   Seal the operation, locally cancel pending attempts, and finalize their open requests.
   */
  readonly finish: (options: {
    readonly end: AdvisorOperationEnd;
    readonly now: number
  }) => void;
  /**
   Publish current detached containers.
   */
  readonly snapshot: () => AdvisorOperationSnapshot;
};

//endregion Ledger
