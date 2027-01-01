/**
 Observe one provider dispatch without allowing late results to reopen a sealed operation. @module
 */
import type {
  AssistantMessage,
  Usage,
} from '@earendil-works/pi-ai';
import type { ReadonlyDeep, } from 'type-fest';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ForeignHostCapability, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import type { AdvisorOperationLedger, } from './operation-ledger.ts';
import type { AdvisorCandidateIdentity, } from './operation-candidates.ts';
import {
  assertAdvisorProviderAvailable,
  isAdvisorCreditExhaustion,
} from './provider-credit.ts';
import { copyAdvisorUsage, } from './operation-usage.ts';
import { extractAdvisorText, } from './advisor-client.ts';
import { AdvisorCompletionError, } from './advisor-completion-error.ts';
import { ADVISOR_INITIAL_RECOVERY, } from './constants.ts';
import type {
  AdvisorAttemptRecord,
  AdvisorAttemptState,
  AdvisorDispatchMetadata,
  AdvisorRequestOutcome,
  AdvisorRequestRecord,
  AdvisorRequestRecovery,
} from './operation-types.ts';

/**
 Provider-attempt logger root.
 */
const l = tagged({ tag: 'advisor/operation-attempt', },);

/**
 Model-specific evidence metrics retained for every attempt.
 */
export type AdvisorOperationCandidate = AdvisorCandidateIdentity & {
  /**
   Serialized evidence characters.
   */
  readonly contextChars: number;
  /**
   Model-specific input estimate.
   */
  readonly estimatedInputTokens: number;
  /**
   Whether this endpoint received reduced evidence.
   */
  readonly truncated: boolean;
  /**
   Whether an empty answer may be asked again with a request that differs.

   True when the endpoint advertises a reasoning level strictly below the one
   Advisor asks at. The scheduler reads it to decide whether a second request to
   this endpoint could say anything the first did not.
   */
  readonly lowerReasoningAvailable: boolean;
};

/**
 Attempt fields one write settles.
 
 The request history, its usage, and whether that usage may still grow are
 derived from the requests themselves, so no write may set them here.
 */
type AdvisorAttemptChanges = {
  /**
   Where this attempt now stands.
   */
  readonly state?: AdvisorAttemptState;
  /**
   Local time of the latest request's dispatch.
   */
  readonly dispatchedAtMs?: number;
  /**
   Local finalization time, not proof of remote settlement.
   */
  readonly endedAtMs?: number;
  /**
   Requested reasoning level of the latest request, absent for non-reasoning models.
   */
  readonly reasoning?: string;
  /**
   Serialized evidence characters of the latest request.
   */
  readonly contextChars?: number;
  /**
   Host estimator's count for the latest request.
   */
  readonly estimatedInputTokens?: number;
  /**
   Whether the latest request's evidence was cut to fit its budget.
   */
  readonly truncated?: boolean;
  /**
   Provider terminal state, when one actually arrived.
   */
  readonly stopReason?: string;
  /**
   Provider error text or the thrown failure's text.
   */
  readonly diagnostic?: string;
};

/**
 Provider invocation boundary, including streaming observations.
 */
export type AdvisorDispatch = (options: {
  /**
   Candidate selected from this operation's eligible pool.
   */
  readonly candidate: AdvisorOperationCandidate;
  /**
   Why this attempt was started, which decides the level the client asks at.
   */
  readonly recovery: AdvisorRequestRecovery;
  /**
   Shared operation-owned cancellation signal.
   */
  readonly signal: ForeignHostCapability<AbortSignal>;
  /**
   Called synchronously immediately before actual provider invocation.
   */
  readonly onDispatch: (metadata: AdvisorDispatchMetadata) => void;
  /**
   Called at each request's own boundary, before another may be sent.
   */
  readonly onRequestSettled: (outcome: AdvisorRequestOutcome) => void;
  /**
   Latest available detached usage counters.
   */
  readonly onUsage: (usage: ReadonlyDeep<Usage>) => void;
}) => Promise<AssistantMessage>;

/**
 Scheduler notification for a settled attempt.
 */
export type AdvisorAttemptCompletion = {
  /**
   Operation-local identity.
   */
  readonly id: number;
  /**
   Whether bounded same-model no-text recovery is possible.
   */
  readonly empty: boolean;
};

/**
 Execute and record one attempt, preserving provider failures as scheduler outcomes.
 
 @param options - operation-owned capabilities and cutoff policy
 
 @returns settled-attempt identity and no-text recovery eligibility
 
 @mutates options - invokes provider, ledger, and progress capabilities
 
 @example
 ```ts
 const completion = await observeAdvisorAttempt({ id, candidate, ledger, complete, signal, now, graceMs, notify });
 ```
 */
export async function observeAdvisorAttempt(options: ForeignHostCapability<{
  readonly id: number;
  readonly candidate: AdvisorOperationCandidate;
  readonly ledger: AdvisorOperationLedger;
  readonly complete: AdvisorDispatch;
  readonly signal: ForeignHostCapability<AbortSignal>;
  readonly now: () => number;
  readonly graceMs: number;
  readonly notify: () => void;
}>,): Promise<AdvisorAttemptCompletion> {
  /**
   Operation-local services.
   */
  const {
    id,
    candidate,
    ledger,
    complete,
    signal,
    now,
    graceMs,
    notify,
  } = options;
  /**
   Branch-local logger preserves lifecycle evidence without exposing review content.
   */
  const innerL = tagged({
    tag: observeAdvisorAttempt.name,
    l,
  },);
  /**
   Requests this attempt has sent, in dispatch order, each finalized at its own boundary.
   */
  const requests: AdvisorRequestRecord[] = [];

  /**
   Publish this attempt with every request it has sent.
   
   The attempt's usage is derived from its request entries when the ledger
   publishes a snapshot, so one request's usage is counted exactly once.
   
   @param changes - attempt fields this write settles
   
   @returns the attempt as published, which the ledger now holds
   */
  function publish(changes: AdvisorAttemptChanges,): AdvisorAttemptRecord {
    /**
     Attempt as the ledger last published it, which this write builds on.
     */
    const current = ledger.attempt(id,);
    /**
     Attempt state after this write, which decides whether its accounting is still open.
     */
    const state = changes.state ?? current.state;
    /**
     Whether any request this attempt sent may still add to its usage.
     */
    const requestOpen = requests.some(function incomplete(entry: AdvisorRequestRecord,): boolean {
      return entry.usageIncomplete;
    },);
    /**
     Attempt carrying its own request history, written as one replacement.
     */
    const value: AdvisorAttemptRecord = {
      ...current,
      ...changes,
      requests: [...requests,],
      usageIncomplete: requestOpen
        || (state === 'preparing')
        || (state === 'running'),
    };
    ledger.record(value,);
    return value;
  }

  /**
   Replace the request that is still open, which is always the last one sent.
   
   @param entry - settled or updated request entry
   */
  function replaceOpenRequest(entry: AdvisorRequestRecord,): void {
    requests[requests.length - 1] = entry;
    ledger.recordRequest(entry,);
  }

  innerL.debug(`observing ${candidate.model}; attemptId=${String(id,)}`,);
  try {
    /**
     Terminal response; the scheduler races this work against local cutoffs.
     */
    const response = await complete({
      candidate,
      recovery: ledger
        .attempt(id,)
        .recovery,
      signal,
      onDispatch(metadata): void {
        /**
         Re-read exclusions after asynchronous authentication or scope preparation.
         */
        const current = ledger.snapshot();
        signal.throwIfAborted();
        if (now() >= (current.collectionEndsAtMs ?? current.deadlineAtMs))
          throw new AdvisorCompletionError('advisor: collection or operation deadline elapsed before provider dispatch',);
        assertAdvisorProviderAvailable({
          provider: candidate.provider,
          blockedProviders: current.blockedProviders,
        },);
        /**
         This attempt's latest snapshot, which names the attempt number this request belongs to.
         */
        const attemptRecord = ledger.attempt(id,);
        /**
         Evidence characters the request boundary reported, or the candidate's own.
         */
        const contextChars = metadata.contextChars ?? candidate.contextChars;
        /**
         Input estimate the request boundary reported, or the candidate's own.
         */
        const estimatedInputTokens = metadata.estimatedInputTokens ?? candidate.estimatedInputTokens;
        /**
         Whether the request boundary reported truncated evidence, or the candidate's own.
         */
        const truncated = metadata.truncated ?? candidate.truncated;
        /**
         Why this request was sent: what the request boundary reported, and
         otherwise the reason this attempt was started for.
         */
        const recovery = metadata.recovery ?? ADVISOR_INITIAL_RECOVERY;
        /**
         One request entry, opened before its provider is invoked.
         */
        const entry: AdvisorRequestRecord = {
          request: requests.length + 1,
          attemptId: id,
          attempt: attemptRecord.attempt,
          model: candidate.model,
          recovery,
          dispatchedAtMs: now(),
          contextChars,
          estimatedInputTokens,
          truncated,
          state: 'running',
          usageIncomplete: true,
          ...(metadata.reasoning === undefined ? {} : { reasoning: metadata.reasoning, }),
        };
        requests.push(entry,);
        ledger.recordRequest(entry,);
        publish({
          ...(metadata.reasoning === undefined ? {} : { reasoning: metadata.reasoning, }),
          contextChars,
          estimatedInputTokens,
          truncated,
          state: 'running',
          dispatchedAtMs: entry.dispatchedAtMs,
        },);
        notify();
      },
      onRequestSettled(outcome): void {
        /**
         Request this report belongs to, absent once the operation sealed it.
         */
        const open = requests.at(-1,);
        if ((open === undefined) || (open.state !== 'running'))
          return;
        replaceOpenRequest({
          ...open,
          state: outcome.stopReason === undefined ? 'failed' : 'answered',
          endedAtMs: now(),
          ...(outcome.stopReason === undefined ? {} : { stopReason: outcome.stopReason, }),
          ...(outcome.diagnostic === undefined ? {} : { diagnostic: outcome.diagnostic, }),
          ...(outcome.usage === undefined ? {} : { usage: outcome.usage, }),
          usageIncomplete: (outcome.stopReason !== 'stop') && (outcome.stopReason !== 'length'),
        },);
        // The entry is written here, and the next dispatch or the terminal write
        // publishes it: a settlement on its own adds no state a reader can act on.
        publish({},);
      },
      onUsage(usage): void {
        /**
         Request currently awaiting its terminal message.
         */
        const open = requests.at(-1,);
        if ((open === undefined) || (open.state !== 'running'))
          return;
        replaceOpenRequest({
          ...open,
          usage: copyAdvisorUsage(usage,),
          usageIncomplete: true,
        },);
        // Usage arrives per stream event, so it never publishes progress: the
        // request's settlement does, which is one update per transition.
        publish({},);
      },
    },);
    /**
     Current cutoff state may have changed while the provider was pending.
     */
    const current = ledger.snapshot();
    if ((current.end !== undefined) || signal.aborted
      || (now() >= (current.collectionEndsAtMs ?? current.deadlineAtMs)))
      return {
        id,
        empty: false,
      };
    /**
     Successful terminal states, never partial, deferred, tool-use, or aborted text.
     */
    const successful = (response.stopReason === 'stop') || (response.stopReason === 'length');
    /**
     Original visible text, retained only after operational validation.
     */
    const text = extractAdvisorText(response,);
    /**
     Empty text is recoverable only for successful terminal responses.
     */
    const empty = successful && (text.trim() === '');
    /**
     Diagnostic remains distinct from successful review content.
     */
    const diagnostic = response.errorMessage ?? `stopReason=${response.stopReason}`;
    publish({
      endedAtMs: now(),
      stopReason: response.stopReason,
      state: successful ? empty ? 'empty' : 'succeeded' : 'failed',
      ...(successful ? empty ? { diagnostic: 'successful response contained no visible text', } : {} : { diagnostic, }),
    },);
    if ((response.stopReason === 'error') && isAdvisorCreditExhaustion(diagnostic,))
      ledger.blockProvider(candidate.provider,);
    if (successful && (!empty)) {
      ledger.collect({
        review: {
          attemptId: id,
          model: candidate.model,
          text,
          lengthLimited: response.stopReason === 'length',
        },
        collectionEndsAtMs: now() + graceMs,
      },);
    }
    notify();
    return {
      id,
      empty,
    };
  }
  catch (error) {
    /**
     Retain a readable failure while keeping thrown provider objects out of session state.
     */
    const diagnostic = caughtValueText(error,);
    innerL.debug(`provider or preparation failed for ${candidate.model}: ${diagnostic}`,);
    /**
     Caller cancellation and cutoffs take precedence over a concurrently thrown provider error.
     */
    const current = ledger.snapshot();
    if ((current.end === undefined) && (!signal.aborted)
      && (now() < (current.collectionEndsAtMs ?? current.deadlineAtMs))) {
      publish({
        state: 'failed',
        endedAtMs: now(),
        diagnostic,
      },);
      if ((ledger.attempt(id,)
        .dispatchedAtMs
        !== undefined) && isAdvisorCreditExhaustion(diagnostic,))
        ledger.blockProvider(candidate.provider,);
      notify();
    }
    return {
      id,
      empty: false,
    };
  }
}
