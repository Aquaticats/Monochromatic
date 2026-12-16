/**
 Assertions over the transient progress rows a real Pi host received. @module
 */
import assert from 'node:assert/strict';
import * as v from 'valibot';
import {
  ADVISOR_NO_TEXT_RECOVERY,
  advisorStartReasonText,
} from '@monochromatic-dev/agent-harness-shared-advisor/ts';

//region Bounds

/**
 Preparation, actual dispatch, and terminal observation are the per-attempt update boundaries.
 */
const MAX_PROGRESS_EVENTS_PER_ATTEMPT = 3;
/**
 Review labels the fixtures return, none of which a progress row may carry.
 */
const FIXTURE_REVIEW_TEXTS = [
  'INITIAL_REVIEW',
  'ALTERNATE_REVIEW',
] as const;
/**
 Failure text the credit fixture answers with, which a row must never repeat.
 */
const PRIVATE_PROVIDER_PAYLOAD = 'PRIVATE_PROVIDER_PAYLOAD';
/**
 Model the scenarios without an explicit request are ranked onto first.
 */
const FIRST_RANKED_MODEL = 'fixture-credit/a';

//endregion Bounds

//region Helpers

/**
 Read the complete partial results a host reported for one operation.

 @param events - complete JSON-mode event stream

 @returns serialized partial results in arrival order
 */
function progressPayloads(events: readonly Readonly<Record<string, unknown>>[],): readonly string[] {
  return events
    .filter(function partial(event): boolean {
      return event.type
        === 'tool_execution_update';
    },)
    .map(function payload(update): string {
      return JSON.stringify(update.partialResult,);
    },);
}

/**
 Assert that one row named a reason, in the product's own wording rather than a copy of it.

 @param payloads - complete partial results the host reported

 @param expected - wording the product renders for that reason

 @param what - the reason a reader needs, for the failure message
 */
function verifyRowNames({
  payloads,
  expected,
  what,
}: {
  readonly payloads: readonly string[];
  readonly expected: string;
  readonly what: string;
},): void {
  assert.notEqual(
    expected,
    '',
    `the ${what} reason the scheduler records must read as a reason`,
  );
  assert.ok(
    payloads.some(function names(payload: string,): boolean {
      return payload.includes(expected,);
    },),
    `no progress row named the ${what} reason a reader needs`,
  );
}

//endregion Helpers

//region Public API

/**
 Verify the progress rows of one real host run: their volume, their privacy, and what they said.
 
 @param mode - finite fixture scenario the host ran
 
 @param events - complete JSON-mode event stream
 
 @param operation - verified persisted operation the rows derived from
 
 @param dispatchCount - provider requests the independent trace recorded
 
 @example
 ```ts
 verifyAdvisorHostProgress({ mode, events, operation, dispatchCount });
 ```
 */
export function verifyAdvisorHostProgress({
  mode,
  events,
  operation,
  dispatchCount,
}: {
  readonly mode: string;
  readonly events: readonly Readonly<Record<string, unknown>>[];
  readonly operation: Readonly<Record<string, unknown>>;
  readonly dispatchCount: number;
},): void {
  /**
   Every transient row the host received, in arrival order.
   */
  const payloads = progressPayloads(events,);
  assert.ok(
    payloads.length > 0,
    'missing real host tool updates',
  );
  assert.ok(
    payloads.length <= ((dispatchCount * MAX_PROGRESS_EVENTS_PER_ATTEMPT)
      + 1),
    'progress must be transition-bounded, not token-driven',
  );
  /**
   Row the host received first, which the scheduler publishes when it selects a
   model and before any provider request exists.
   */
  const [firstPayload,] = payloads;
  assert.ok(
    firstPayload?.includes('attempt 1: preparing',) === true,
    'the first row must name the selected model before its provider is asked',
  );
  /**
   Row the host received last, which the sealed operation publishes.
   */
  const lastPayload = payloads.at(-1,);
  assert.ok(
    lastPayload?.includes('Advisor running',) !== true,
    'the last row must name the terminal state, not the state the row started in',
  );
  assert.ok(
    lastPayload?.includes('Advisor collecting',) !== true,
    'the last row must name the terminal state, not the state the row started in',
  );
  for (const payload of payloads) {
    assert.ok(
      !payload.includes(PRIVATE_PROVIDER_PAYLOAD,),
      'progress must not carry a provider payload',
    );
    for (const reviewText of FIXTURE_REVIEW_TEXTS)
      assert.ok(
        !payload.includes(reviewText,),
        'progress must not carry review text',
      );
    assert.deepEqual(
      v.parse(
        v.record(
          v.string(),
          v.unknown(),
        ),
        v.parse(
          v.record(
            v.string(),
            v.unknown(),
          ),
          JSON.parse(payload,),
        )
          .details,
      ),
      { kind: 'advisor-progress', },
    );
  }
  if (mode === 'serial-credit')
    verifyRowNames({
      payloads,
      expected: advisorStartReasonText('fallback',),
      what: 'fallback',
    },);
  if (mode === 'no-text-recovery') {
    // The recovery note is main's, and the scheduling decision beside it is this
    // round's: the row names the recovery, and the ledger names why the attempt
    // was started without either saying the same thing twice.
    verifyRowNames({
      payloads,
      expected: `recovery=${ADVISOR_NO_TEXT_RECOVERY}`,
      what: 'no-text',
    },);
    /**
     Attempts the ledger recorded for the model that first answered with no visible text.
     */
    const attempts = v.parse(
      v.array(v.object({
        model: v.string(),
        startReason: v.exactOptional(v.string(),),
      },),),
      operation.attempts,
    );
    assert.equal(
      attempts.length,
      2,
      'a no-text answer asks the same model once more',
    );
    /**
     The two attempts in dispatch order.
     */
    const [firstAttempt, retryAttempt,] = attempts;
    assert.equal(
      firstAttempt?.startReason,
      'initial',
    );
    assert.equal(
      retryAttempt?.startReason,
      'no-text-retry',
    );
    assert.equal(
      firstAttempt?.model,
      FIRST_RANKED_MODEL,
    );
    assert.equal(
      retryAttempt?.model,
      firstAttempt?.model,
      'the retry must address the model that answered with no text',
    );
  }
  if (mode === 'slow-provider') {
    assert.ok(
      payloads.some(function namesElapsed(payload: string,): boolean {
        return payload.includes('deadline remaining',);
      },),
      'a row read while a provider is slow must carry the remaining deadline',
    );
    assert.ok(
      payloads.some(function namesRunningAttempt(payload: string,): boolean {
        return payload.includes(`${FIRST_RANKED_MODEL} attempt 1: running`,);
      },),
      'the row must name the model and attempt that is running',
    );
  }
}

//endregion Public API
