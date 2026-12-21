/**
 Regression control for canonical goal-event parsing in runtime verification.
 
 @module
 */

import { SessionManager, } from '@earendil-works/pi-coding-agent';

import { GOAL_STATE_ENTRY_TYPE, } from './constants.ts';
import { requireCondition, } from './pi-runtime-verifier-access.ts';
import { latestGoalStateEventIsReviewUnavailable, } from './pi-runtime-verifier-completion.ts';
import {
  goalEventCount,
  goalEventKinds,
} from './pi-runtime-verifier-session.ts';

//region Fixture contracts

/**
 One custom entry appended to a disposable in-memory session.
 */
type CustomEntryFixture = {
  readonly customType: string;
  readonly data: unknown;
};

/**
 Non-goal custom type proving canonical custom-type filtering.
 */
const OTHER_CUSTOM_TYPE = 'other-extension';

/**
 Expected observed goal kinds in branch order.
 */
const EXPECTED_ORDERED_KINDS = [
  'run_started',
  'continuation_issued',
  'run_cleared',
] as const;

//endregion Fixture contracts

//region Disposable session fixture

/**
 Create in-memory session holding supplied custom entries in order.
 
 @param entries - custom entries appended as one selected branch
 
 @returns disposable Pi session manager
 
 @mutates entries - none; each fixture object is read to append one custom entry
 
 @example
 ```ts
 createSessionFixture([{ customType: 'goal:state', data: event }]);
 ```
 */
function createSessionFixture(
  entries: readonly CustomEntryFixture[],
): SessionManager {
  /**
   In-memory session owning no file and no shared state.
   */
  const sessionManager = SessionManager.inMemory('pi-goal-event-validation',);
  for (const entry of entries) {
    sessionManager.appendCustomEntry(
      entry.customType,
      entry.data,
    );
  }
  return sessionManager;
}

/**
 Compare ordered strings exactly.
 
 @param actual - observed sequence
 
 @param expected - required sequence
 
 @returns whether both sequences hold the same strings in the same order
 
 @example
 ```ts
 orderedKindsEqual(['run_started'], ['run_started']);
 ```
 */
function orderedKindsEqual(
  {
    actual,
    expected,
  }: {
    readonly actual: readonly string[];
    readonly expected: readonly string[];
  },
): boolean {
  return (actual.length === expected.length)
    && actual.every(function kindMatchesAt(
      kind,
      index,
    ) {
      return kind === expected[index];
    },);
}

//endregion Disposable session fixture

//region Regression controls

/**
 Verify runtime event checks reject malformed private events and preserve valid order.
 
 @returns validation scenario summary
 
 @throws when malformed events are counted, order differs, or stale success is accepted
 
 @example
 ```ts
 verifyGoalEventValidation();
 ```
 */
function verifyGoalEventValidation(): string {
  /**
   Complete run-start event satisfying canonical parser.
   */
  const validRunStarted = {
    kind: 'run_started',
    runId: 'run-1',
    generationId: 'generation-1',
    objective: 'Verify private goal event parsing',
    startedAt: '2026-08-26T00:00:00.000Z',
    startBoundary: 'leaf-start',
    continuationSequence: 0,
    transitionedAt: '2026-08-26T00:00:00.000Z',
  };
  /**
   Malformed run-start missing every required property except kind.
   */
  const malformedRunStarted = { kind: 'run_started', };
  /**
   Complete continuation event satisfying canonical parser.
   */
  const validContinuation = {
    kind: 'continuation_issued',
    runId: 'run-1',
    generationId: 'generation-1',
    continuationSequence: 1,
    transitionedAt: '2026-08-26T00:01:00.000Z',
  };
  /**
   Malformed clear event missing canonical required properties.
   */
  const malformedRunCleared = { kind: 'run_cleared', };
  /**
   Complete clear event satisfying canonical parser.
   */
  const validRunCleared = {
    kind: 'run_cleared',
    runId: 'run-1',
    generationId: 'generation-1',
    clearedAt: '2026-08-26T00:02:00.000Z',
  };
  /**
   Complete reviewer-exhaustion event satisfying canonical parser.
   */
  const validReviewUnavailable = {
    kind: 'review_unavailable',
    runId: 'run-1',
    generationId: 'generation-1',
    attemptedReviewerIdentities: ['review/model',],
    diagnostic: 'No reviewer available',
    terminalAt: '2026-08-26T00:03:00.000Z',
  };
  /**
   Malformed reviewer-exhaustion event missing canonical required properties.
   */
  const malformedReviewUnavailable = { kind: 'review_unavailable', };

  /**
   Mixed branch holding valid, malformed, and unrelated entries in known order.
   */
  const mixedSession = createSessionFixture([
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: validRunStarted,
    },
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: malformedRunStarted,
    },
    {
      customType: OTHER_CUSTOM_TYPE,
      data: validRunStarted,
    },
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: validContinuation,
    },
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: malformedRunCleared,
    },
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: validRunCleared,
    },
  ],);
  /**
   Canonical run-start count after ignoring malformed same-kind payload.
   */
  const runStartedCount = goalEventCount({
    sessionManager: mixedSession,
    kind: 'run_started',
  },);
  requireCondition({
    condition: runStartedCount === 1,
    message: `goal event count counted malformed run_started payloads: expected 1, received ${String(runStartedCount)}`,
  },);
  /**
   Canonical clear count after ignoring malformed same-kind payload.
   */
  const runClearedCount = goalEventCount({
    sessionManager: mixedSession,
    kind: 'run_cleared',
  },);
  requireCondition({
    condition: runClearedCount === 1,
    message: `goal event count counted malformed run_cleared payloads: expected 1, received ${String(runClearedCount)}`,
  },);
  /**
   Branch goal kinds preserving valid events and dropping malformed ones.
   */
  const branchKinds = goalEventKinds(mixedSession.getBranch(),);
  requireCondition({
    condition: orderedKindsEqual({
      actual: branchKinds,
      expected: EXPECTED_ORDERED_KINDS,
    },),
    message: `branch goal event kinds differed: ${branchKinds.join(', ')}`,
  },);
  /**
   All-session goal kinds preserving the same valid order.
   */
  const allKinds = goalEventKinds(mixedSession.getEntries(),);
  requireCondition({
    condition: orderedKindsEqual({
      actual: allKinds,
      expected: EXPECTED_ORDERED_KINDS,
    },),
    message: `all-session goal event kinds differed: ${allKinds.join(', ')}`,
  },);

  /**
   Selected branch whose latest valid event records reviewer exhaustion.
   */
  const validLatestSession = createSessionFixture([
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: validReviewUnavailable,
    },
  ],);
  requireCondition({
    condition: latestGoalStateEventIsReviewUnavailable(validLatestSession
      .getBranch(),),
    message: 'valid latest review_unavailable event was rejected',
  },);
  /**
   Branch retaining stale valid success before malformed latest goal-state entry.
   */
  const staleThenMalformedSession = createSessionFixture([
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: validReviewUnavailable,
    },
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: malformedReviewUnavailable,
    },
  ],);
  requireCondition({
    condition: !latestGoalStateEventIsReviewUnavailable(staleThenMalformedSession
      .getBranch(),),
    message: 'malformed latest goal-state entry accepted stale review_unavailable success',
  },);
  /**
   Branch whose valid latest exhaustion follows an earlier malformed entry.
   */
  const malformedThenValidSession = createSessionFixture([
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: malformedReviewUnavailable,
    },
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: validReviewUnavailable,
    },
  ],);
  requireCondition({
    condition: latestGoalStateEventIsReviewUnavailable(malformedThenValidSession
      .getBranch(),),
    message: 'valid latest review_unavailable after malformed entry was rejected',
  },);
  /**
   Branch whose valid review-unavailable is followed by a later valid clear.
   */
  const staleThenClearedSession = createSessionFixture([
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: validReviewUnavailable,
    },
    {
      customType: GOAL_STATE_ENTRY_TYPE,
      data: validRunCleared,
    },
  ],);
  requireCondition({
    condition: !latestGoalStateEventIsReviewUnavailable(staleThenClearedSession
      .getBranch(),),
    message: 'stale review_unavailable was accepted after later valid clear',
  },);
  return 'goal event validation: malformed payloads ignored, order preserved, malformed latest completion rejected';
}

//endregion Regression controls

export { verifyGoalEventValidation, };
