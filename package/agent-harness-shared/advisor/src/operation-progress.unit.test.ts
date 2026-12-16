/** Bounded progress text derived only from the operation ledger. @module */
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  ADVISOR_NO_TEXT_RECOVERY,
  createAdvisorOperationLedger,
  type AdvisorAttemptRecord,
  type AdvisorAttemptStartReason,
  type AdvisorAttemptState,
  type AdvisorRequestRecovery,
  formatAdvisorProgress,
  runAdvisorOperation,
} from '../dist/final/node/index.mjs';
import { operationFixture, } from './operation-test-fixture.ts';

//region Fixture values

/**
 Serialized evidence one prepared attempt carries, well above a truncation cap.
 */
const FIXTURE_CONTEXT_CHARS = 182_000;
/**
 Input estimate the host's own counter reports for that evidence.
 */
const FIXTURE_ESTIMATED_INPUT_TOKENS = 45_500;
/**
 Reasoning level the fixture provider was asked for.
 */
const FIXTURE_REASONING = 'high';
/**
 Absolute operation limit every progress reading is measured against.
 */
const FIXTURE_DEADLINE_MS = 241_000;
/**
 Time a still-running provider has held the operation open when its row is read.
 */
const FIXTURE_ELAPSED_MS = 12_000;
/**
 Refusal the fixture provider answers a request that fits nothing with.
 */
const CREDIT_ERROR = '402: {"message":"You are out of credits."}';
/**
 Failure text a test asserts never reaches a progress row.
 */
const PRIVATE_PROVIDER_PAYLOAD = 'PRIVATE_PROVIDER_PAYLOAD';
/**
 Review text a test asserts never reaches a progress row.
 */
const PRIVATE_REVIEW_TEXT = 'PRIVATE_REVIEW_TEXT';

//endregion Fixture values

//region Attempt records

/**
 Fields one fixture attempt states, with the ledger fields a claim does not name defaulted.
 */
type AttemptOverrides = {
  readonly id: number;
  readonly model: string;
  readonly state: AdvisorAttemptState;
  readonly attempt?: number;
  readonly dispatchedAtMs?: number;
  readonly endedAtMs?: number;
  readonly reasoning?: string;
  readonly stopReason?: string;
  readonly diagnostic?: string;
  readonly startReason?: AdvisorAttemptStartReason;
  readonly recovery?: AdvisorRequestRecovery;
};

/**
 Build one attempt record through the ledger's own record shape.

 @param overrides - fields the test's claim is about

 @returns attempt record the ledger accepts

 @example
 ```ts
 const record = attemptRecord({ id: 1, model: 'p/a', state: 'running' });
 ```
 */
function attemptRecord(overrides: AttemptOverrides,): AdvisorAttemptRecord {
  return {
    provider: overrides.model.split('/',)[0] ?? 'fixture',
    attempt: 1,
    recovery: overrides.recovery ?? 'initial',
    requests: [],
    startedAtMs: 0,
    contextChars: FIXTURE_CONTEXT_CHARS,
    estimatedInputTokens: FIXTURE_ESTIMATED_INPUT_TOKENS,
    truncated: false,
    usageIncomplete: true,
    ...overrides,
  };
}

//endregion Attempt records

await describe({ name: '', children: [
  describe({ name: formatAdvisorProgress.name, children: [
    it({ name: 'keeps a slow provider row readable while it waits for an answer', fn: async (): Promise<void> => {
      const ledger = createAdvisorOperationLedger({ startedAtMs: 0, deadlineAtMs: FIXTURE_DEADLINE_MS, },);
      ledger.record(attemptRecord({ id: 1, model: 'other/beta', state: 'running', dispatchedAtMs: 1_000, reasoning: FIXTURE_REASONING, },),);
      const progress = formatAdvisorProgress({ operation: ledger.snapshot(), now: FIXTURE_ELAPSED_MS, },);
      expect(progress,).toContain('other/beta attempt 1: running',);
      expect(progress,).toContain(`${String(FIXTURE_CONTEXT_CHARS,)} chars`,);
      expect(progress,).toContain(`reasoning=${FIXTURE_REASONING}`,);
      expect(progress,).toContain(`elapsed ${String(FIXTURE_ELAPSED_MS,)}ms`,);
      expect(progress,).toContain(`deadline remaining ${String(FIXTURE_DEADLINE_MS - FIXTURE_ELAPSED_MS,)}ms`,);
    }, },),
    it({ name: 'names the no-text recovery once, in the record\'s own reason', fn: async (): Promise<void> => {
      const ledger = createAdvisorOperationLedger({ startedAtMs: 0, deadlineAtMs: FIXTURE_DEADLINE_MS, },);
      ledger.record(attemptRecord({
        id: 1,
        model: 'other/beta',
        state: 'empty',
        dispatchedAtMs: 1_000,
        endedAtMs: 2_000,
        stopReason: 'stop',
        diagnostic: 'successful response contained no visible text',
      },),);
      ledger.record(attemptRecord({
        id: 2,
        model: 'other/beta',
        attempt: 2,
        state: 'running',
        dispatchedAtMs: 2_100,
        recovery: ADVISOR_NO_TEXT_RECOVERY,
        startReason: 'no-text-retry',
      },),);
      const progress = formatAdvisorProgress({ operation: ledger.snapshot(), now: FIXTURE_ELAPSED_MS, },);
      expect(progress,).toContain('other/beta attempt 1: empty',);
      expect(progress,).toContain('other/beta attempt 2: running',);
      expect(progress,).toContain(`recovery=${ADVISOR_NO_TEXT_RECOVERY}`,);
      /**
       Occurrences of the recovery note in the row, which must be the one the
       attempt's own record carries.
       */
      const notes = progress.split('recovery=',).length - 1;
      expect(notes,).toBe(1,);
    }, },),
    it({ name: 'names the fallback and the model it left behind', fn: async (): Promise<void> => {
      const ledger = createAdvisorOperationLedger({ startedAtMs: 0, deadlineAtMs: FIXTURE_DEADLINE_MS, },);
      ledger.record(attemptRecord({
        id: 1,
        model: 'prov/alpha',
        state: 'failed',
        dispatchedAtMs: 1_000,
        endedAtMs: 2_000,
        stopReason: 'error',
        diagnostic: CREDIT_ERROR,
      },),);
      ledger.record(attemptRecord({ id: 2, model: 'other/beta', state: 'running', dispatchedAtMs: 2_100, startReason: 'fallback', },),);
      const progress = formatAdvisorProgress({ operation: ledger.snapshot(), now: FIXTURE_ELAPSED_MS, },);
      expect(progress,).toContain('prov/alpha attempt 1: failed',);
      expect(progress,).toContain('other/beta attempt 1: running',);
      expect(progress,).toContain('fallback to this model',);
    }, },),
    it({ name: 'names the reviewer the launch delay overlapped', fn: async (): Promise<void> => {
      const ledger = createAdvisorOperationLedger({ startedAtMs: 0, deadlineAtMs: FIXTURE_DEADLINE_MS, },);
      ledger.record(attemptRecord({ id: 1, model: 'prov/alpha', state: 'running', dispatchedAtMs: 1_000, },),);
      ledger.record(attemptRecord({ id: 2, model: 'other/beta', state: 'running', dispatchedAtMs: 11_000, startReason: 'hedge', },),);
      const progress = formatAdvisorProgress({ operation: ledger.snapshot(), now: FIXTURE_ELAPSED_MS, },);
      expect(progress,).toContain('prov/alpha attempt 1: running',);
      expect(progress,).toContain('other/beta attempt 1: running',);
      expect(progress,).toContain('overlapping reviewer after the launch delay',);
    }, },),
    it({ name: 'keeps provider failures and review text out of a fallback row', fn: async (): Promise<void> => {
      const ledger = createAdvisorOperationLedger({ startedAtMs: 0, deadlineAtMs: FIXTURE_DEADLINE_MS, },);
      ledger.record(attemptRecord({
        id: 1,
        model: 'prov/alpha',
        state: 'failed',
        diagnostic: PRIVATE_PROVIDER_PAYLOAD,
      },),);
      ledger.blockProvider('prov',);
      ledger.record(attemptRecord({ id: 2, model: 'other/beta', state: 'succeeded', startReason: 'fallback', },),);
      ledger.collect({ review: { attemptId: 2, model: 'other/beta', text: PRIVATE_REVIEW_TEXT, lengthLimited: false, }, collectionEndsAtMs: 50, },);
      const progress = formatAdvisorProgress({ operation: ledger.snapshot(), now: FIXTURE_ELAPSED_MS, },);
      expect(progress,).toContain('fallback to this model',);
      expect(progress,).toContain('Credit-exhausted providers excluded for this call: prov',);
      expect(progress,).not.toContain(PRIVATE_PROVIDER_PAYLOAD,);
      expect(progress,).not.toContain(PRIVATE_REVIEW_TEXT,);
    }, },),
    it({ name: 'reports caller cancellation with every attempt state it sealed', fn: async (): Promise<void> => {
      const ledger = createAdvisorOperationLedger({ startedAtMs: 0, deadlineAtMs: FIXTURE_DEADLINE_MS, },);
      ledger.record(attemptRecord({ id: 1, model: 'prov/alpha', state: 'running', dispatchedAtMs: 1_000, },),);
      ledger.finish({ end: 'caller', now: FIXTURE_ELAPSED_MS, },);
      const progress = formatAdvisorProgress({ operation: ledger.snapshot(), now: FIXTURE_ELAPSED_MS, },);
      expect(progress,).toContain('Advisor caller:',);
      expect(progress,).toContain('prov/alpha attempt 1: cancelled',);
    }, },),
    it({ name: 'reports the exhaustion of every model as the operation end', fn: async (): Promise<void> => {
      const ledger = createAdvisorOperationLedger({ startedAtMs: 0, deadlineAtMs: FIXTURE_DEADLINE_MS, },);
      ledger.record(attemptRecord({ id: 1, model: 'prov/alpha', state: 'failed', endedAtMs: 2_000, },),);
      ledger.record(attemptRecord({ id: 2, model: 'other/beta', state: 'empty', endedAtMs: 3_000, startReason: 'fallback', },),);
      ledger.finish({ end: 'exhausted', now: FIXTURE_ELAPSED_MS, },);
      const progress = formatAdvisorProgress({ operation: ledger.snapshot(), now: FIXTURE_ELAPSED_MS, },);
      expect(progress,).toContain('Advisor exhausted:',);
      expect(progress,).toContain('prov/alpha attempt 1: failed',);
      expect(progress,).toContain('other/beta attempt 1: empty',);
      expect(progress,).toContain('fallback to this model',);
    }, },),
  ], },),
  describe({ name: runAdvisorOperation.name, children: [
    it({ name: 'records the same model being asked again after an answer with no visible text', fn: async (): Promise<void> => {
      const fixture = operationFixture({ plans: { 'p/a': [{ after: 1, text: '  ', }, { after: 1, text: 'usable', },], }, },);
      const result = await fixture.run();
      expect(result.attempts.map(attempt => attempt.model),).toEqual(['p/a', 'p/a',],);
      expect(result.attempts.map(attempt => attempt.startReason),).toEqual(['initial', 'no-text-retry',],);
    }, },),
    it({ name: 'records the fallback when another provider answers after a failure', fn: async (): Promise<void> => {
      const fixture = operationFixture({ plans: {
        'hyper/a': [{ after: 5, stopReason: 'error', error: CREDIT_ERROR, },],
        'other/c': [{ after: 5, text: 'usable', },],
      }, },);
      const result = await fixture.run();
      expect(result.attempts.map(attempt => attempt.model),).toEqual(['hyper/a', 'other/c',],);
      expect(result.attempts.map(attempt => attempt.startReason),).toEqual(['initial', 'fallback',],);
    }, },),
    it({ name: 'records the overlap the launch delay started', fn: async (): Promise<void> => {
      const fixture = operationFixture({ plans: {
        'p/a': [{ after: 15, text: 'initial', },],
        'q/b': [{ after: 3, text: 'alternate', },],
      }, },);
      const result = await fixture.run({ hedgeDelayMs: 10, },);
      expect(result.attempts.map(attempt => attempt.model),).toEqual(['p/a', 'q/b',],);
      expect(result.attempts.map(attempt => attempt.startReason),).toEqual(['initial', 'hedge',],);
    }, },),
  ], },),
], },);
