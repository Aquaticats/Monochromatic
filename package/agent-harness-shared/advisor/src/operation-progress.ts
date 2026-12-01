/**
 Bounded progress text derived only from operation metadata, never review or reasoning content. @module
 */
import type {
  AdvisorAttemptRecord,
  AdvisorOperationSnapshot,
} from './operation-types.ts';
import { ADVISOR_INITIAL_RECOVERY, } from './constants.ts';

/**
 Recovery note one attempt line carries, empty for a newly tried endpoint.

 @param attempt - attempt record to describe

 @returns the reason this attempt was sent, when it is a recovery
 */
function recoveryNote(attempt: AdvisorAttemptRecord,): string {
  return attempt.recovery === ADVISOR_INITIAL_RECOVERY
    ? ''
    : `; recovery=${attempt.recovery}`;
}

/**
 What the scheduler's decision to start an attempt reads as in a rendered row.

 Two decisions a reader needs and no recovery note can carry are the ones this
 table names: an attempt started on another model because the last one left
 nothing usable, and one started beside a running attempt after the launch
 delay. The first dispatch of an operation is its selection and says nothing a
 reader cannot see in the model name, so it carries no label, and a same-model
 retry after an answer with no visible text is already named by the attempt's
 recovery note, so its label stays empty and the row never says it twice. A
 decision this version does not know reads as no label rather than as a guess,
 which is what a row persisted before the ledger recorded start decisions
 holds.
 */
const START_REASON_LABELS: ReadonlyMap<string, string> = new Map([
  [
    'initial',
    '',
  ],
  [
    'no-text-retry',
    '',
  ],
  [
    'fallback',
    'fallback to this model',
  ],
  [
    'hedge',
    'overlapping reviewer after the launch delay',
  ],
],);

/**
 Read the label for one start decision.
 
 @param startReason - decision as the ledger recorded it, absent when the record predates it
 
 @returns reader-facing reason, empty when there is none to show
 
 @example
 ```ts
 advisorStartReasonText('fallback'); // 'fallback to this model'
 ```
 */
export function advisorStartReasonText(startReason?: string,): string {
  return startReason === undefined ? '' : START_REASON_LABELS.get(startReason,) ?? '';
}

/**
 Describe current attempt states without exposing serialized evidence or provider payloads.
 
 Each attempt line carries the model, its ordinal on that endpoint, its state,
 the evidence size and reasoning level it was given, the recovery the request
 that attempt sent is, and, once the scheduler started it for a reason no
 recovery note can carry, that reason.
 
 @param operation - ledger snapshot
 
 @param now - current time for elapsed and remaining durations
 
 @returns compact transition summary
 
 @example
 ```ts
 const text = formatAdvisorProgress({ operation, now: Date.now() });
 ```
 */
export function formatAdvisorProgress({
  operation,
  now,
}: {
  readonly operation: AdvisorOperationSnapshot;
  readonly now: number;
},): string {
  /**
   Each attempt retains its own context and reasoning metadata.
   */
  const attempts = operation.attempts
    .map(function formatAttempt(attempt: AdvisorAttemptRecord,): string {
    /**
     Why the scheduler started this attempt, blank when its start explains itself.
     */
      const reason = advisorStartReasonText(attempt.startReason,);
      return `${attempt.model} attempt ${String(attempt.attempt,)}: ${attempt.state}; ${String(attempt.contextChars,)} chars; reasoning=${attempt.reasoning ?? 'off'}${recoveryNote(attempt,)}${reason === '' ? '' : `; ${reason}`}`;
    },)
    .join('\n',);
  /**
   Local collection timing never implies remote provider termination.
   */
  const collection = operation.collectionEndsAtMs === undefined ? '' : `; collection remaining ${String(Math.max(
    0,
    operation.collectionEndsAtMs - now,
  ),)}ms`;
  return `Advisor ${operation.end ?? (operation.reviews
    .length
    > 0 ? 'collecting' : 'running')}: ${String(operation.reviews
      .length,)} usable reviews; elapsed ${String(Math.max(
    0,
    now - operation.startedAtMs,
  ),)}ms; deadline remaining ${String(Math.max(
    0,
    operation.deadlineAtMs - now,
  ),)}ms${collection}\n${attempts}${operation.blockedProviders
    .length
    === 0 ? '' : `\nCredit-exhausted providers excluded for this call: ${operation.blockedProviders
      .join(', ',)}`}`;
}
